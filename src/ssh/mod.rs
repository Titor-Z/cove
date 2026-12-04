//! 内置 SSH Git 传输服务。
//!
//! 仅支持公钥认证与 `git-upload-pack` / `git-receive-pack` 两个命令。
//! 传输层完全复用 `gitserver-core`，不调用系统 git 子进程。

use std::{collections::HashMap, net::SocketAddr, sync::Arc, time::Duration};

use gitserver_core::{backend::GitBackend, pack::UploadPackRequest, pktline};
use russh::{
    Channel, ChannelId, ChannelMsg, MethodKind, MethodSet,
    keys::{Algorithm, HashAlg, PrivateKey, ssh_key::LineEnding},
    server::{self, Auth, Msg, Server as _, Session, VerifiedPublicKey},
};
use tokio::{io::AsyncWriteExt, net::TcpListener};

use crate::{
    config::Config,
    models::{Repository, User},
    state::AppState,
};

/// 读取或生成 SSH 主机密钥。
pub fn load_or_create_host_key(config: &Config) -> Result<PrivateKey, Box<dyn std::error::Error>> {
    let path = &config.ssh_host_key_path;
    if path.exists() {
        let pem = std::fs::read(path)?;
        return Ok(PrivateKey::from_openssh(pem)?);
    }

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let key = PrivateKey::random(&mut rand::rng(), Algorithm::Ed25519)?;
    let pem = key.to_openssh(LineEnding::LF)?;
    std::fs::write(path, pem.as_bytes())?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let permissions = std::fs::Permissions::from_mode(0o600);
        std::fs::set_permissions(path, permissions)?;
    }

    Ok(key)
}

/// 启动 SSH 服务，直到监听器退出。
pub async fn serve(
    state: AppState,
    bind: SocketAddr,
    host_key: PrivateKey,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut methods = MethodSet::empty();
    methods.push(MethodKind::PublicKey);

    let config = russh::server::Config {
        keys: vec![host_key],
        methods,
        auth_rejection_time: Duration::from_secs(1),
        auth_rejection_time_initial: Some(Duration::ZERO),
        inactivity_timeout: Some(Duration::from_secs(3600)),
        ..Default::default()
    };
    let config = Arc::new(config);

    let listener = TcpListener::bind(bind).await?;
    let mut server = SshServer { state };
    server.run_on_socket(config, &listener).await?;
    Ok(())
}

/// SSH 服务端：为每个连接创建独立处理器。
struct SshServer {
    state: AppState,
}

impl server::Server for SshServer {
    type Handler = SshHandler;

    fn new_client(&mut self, peer_addr: Option<SocketAddr>) -> Self::Handler {
        SshHandler {
            state: self.state.clone(),
            peer_addr,
            fingerprint: None,
            channels: HashMap::new(),
        }
    }

    fn handle_session_error(&mut self, error: <Self::Handler as server::Handler>::Error) {
        tracing::debug!(%error, "SSH 会话结束");
    }
}

/// 单个客户端的认证与通道状态。
struct SshHandler {
    state: AppState,
    peer_addr: Option<SocketAddr>,
    fingerprint: Option<String>,
    channels: HashMap<ChannelId, Channel<Msg>>,
}

impl server::Handler for SshHandler {
    type Error = russh::Error;

    async fn auth_none(&mut self, _user: &str) -> Result<Auth, Self::Error> {
        Ok(Auth::reject())
    }

    async fn auth_password(&mut self, _user: &str, _password: &str) -> Result<Auth, Self::Error> {
        Ok(Auth::reject())
    }

    async fn auth_publickey_offered(
        &mut self,
        _user: &str,
        offer: server::PublicKeyOffer<'_>,
    ) -> Result<Auth, Self::Error> {
        // 探测阶段只检查指纹是否存在，避免触发额外的数据库写入。
        let fingerprint = offer.public_key.fingerprint(HashAlg::Sha256).to_string();
        match self.state.auth.ssh_key_exists(&fingerprint) {
            Ok(true) => Ok(Auth::Accept),
            Ok(false) => Ok(Auth::reject()),
            Err(error) => {
                tracing::warn!(%error, "SSH 公钥探测失败");
                Ok(Auth::reject())
            }
        }
    }

    async fn auth_publickey(
        &mut self,
        _user: &str,
        key: VerifiedPublicKey<'_>,
    ) -> Result<Auth, Self::Error> {
        let fingerprint = key.public_key.fingerprint(HashAlg::Sha256).to_string();
        match self.state.auth.authenticate_ssh_key(&fingerprint) {
            Ok(Some(_user)) => {
                self.fingerprint = Some(fingerprint);
                Ok(Auth::Accept)
            }
            Ok(None) => Ok(Auth::reject()),
            Err(error) => {
                tracing::warn!(%error, "SSH 公钥认证失败");
                Ok(Auth::reject())
            }
        }
    }

    async fn channel_open_session(
        &mut self,
        channel: Channel<Msg>,
        reply: server::ChannelOpenHandle,
        _session: &mut Session,
    ) -> Result<(), Self::Error> {
        self.channels.insert(channel.id(), channel);
        reply.accept().await;
        Ok(())
    }

    async fn exec_request(
        &mut self,
        channel_id: ChannelId,
        data: &[u8],
        session: &mut Session,
    ) -> Result<(), Self::Error> {
        let command = String::from_utf8_lossy(data).trim().to_string();

        let Some(channel) = self.channels.remove(&channel_id) else {
            session.channel_failure(channel_id)?;
            return Ok(());
        };

        let (service, repository, user) = match self.authorize(&command) {
            Ok(target) => target,
            Err(message) => {
                tracing::info!(
                    peer = ?self.peer_addr,
                    command = %command,
                    reason = %message,
                    "拒绝 SSH Git 请求"
                );
                session.channel_failure(channel_id)?;
                session.data(channel_id, format!("{message}\r\n"))?;
                session.eof(channel_id)?;
                return Ok(());
            }
        };

        tracing::info!(
            peer = ?self.peer_addr,
            user = %repository.owner,
            repo = %repository.name,
            service = %service.as_str(),
            "SSH Git 请求"
        );

        session.channel_success(channel_id)?;
        let state = self.state.clone();
        tokio::spawn(async move {
            let result = match service {
                Service::UploadPack => run_upload_pack(channel, state, repository).await,
                Service::ReceivePack => run_receive_pack(channel, state, repository, user).await,
            };

            if let Err(error) = result {
                tracing::warn!(%error, "SSH Git 传输失败");
            }
        });

        Ok(())
    }
}

impl SshHandler {
    /// 解析命令并校验用户与仓库权限。
    fn authorize(&mut self, command: &str) -> Result<(Service, Repository, User), String> {
        let (service, raw_path) = parse_command(command)
            .ok_or_else(|| "仅支持 git-upload-pack 与 git-receive-pack".to_string())?;

        let fingerprint = self
            .fingerprint
            .clone()
            .ok_or_else(|| "SSH 会话未认证".to_string())?;

        // 每次执行命令都重新确认账号状态，禁用后无需等待连接过期。
        let user = self
            .state
            .auth
            .authenticate_ssh_key(&fingerprint)
            .map_err(|error| format!("认证失败: {error}"))?
            .ok_or_else(|| "SSH 公钥已失效".to_string())?;
        let (owner, name) =
            parse_repo_path(&raw_path).ok_or_else(|| "仓库路径不合法".to_string())?;
        let repository = self
            .state
            .repos
            .find(&owner, &name)
            .map_err(|_| format!("仓库 {owner}/{name} 不存在"))?;

        match service {
            Service::UploadPack => {
                if !self.state.repos.can_read(&repository, Some(&user)) {
                    return Err("没有读取该仓库的权限".to_string());
                }
            }
            Service::ReceivePack => {
                if !self.state.repos.can_write(&repository, &user) {
                    return Err("没有写入该仓库的权限".to_string());
                }
            }
        }

        Ok((service, repository, user))
    }
}

/// SSH Git 服务类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Service {
    UploadPack,
    ReceivePack,
}

impl Service {
    fn as_str(self) -> &'static str {
        match self {
            Self::UploadPack => "git-upload-pack",
            Self::ReceivePack => "git-receive-pack",
        }
    }
}

/// 解析 `git-upload-pack '/owner/repo.git'` 形式的命令。
fn parse_command(command: &str) -> Option<(Service, String)> {
    let (program, rest) = command.split_once(char::is_whitespace)?;
    let script = rest.trim();
    let service = match program {
        "git-upload-pack" => Service::UploadPack,
        "git-receive-pack" => Service::ReceivePack,
        _ => return None,
    };

    let path = script
        .trim()
        .trim_matches(|character| character == '\'' || character == '"')
        .trim()
        .to_string();

    if path.is_empty() {
        return None;
    }

    Some((service, path))
}

/// 把 SSH 路径规范化为 `(owner, name)`。
fn parse_repo_path(path: &str) -> Option<(String, String)> {
    let path = path.trim().trim_start_matches('/');
    let path = path.strip_suffix(".git").unwrap_or(path);
    let mut parts = path.split('/');

    let owner = parts.next()?.trim();
    let name = parts.next()?.trim();
    if owner.is_empty() || name.is_empty() || parts.next().is_some() {
        return None;
    }

    if [owner, name]
        .iter()
        .any(|part| part.contains("..") || part.contains('\\'))
    {
        return None;
    }

    Some((owner.to_ascii_lowercase(), name.to_ascii_lowercase()))
}

/// 去掉 Smart HTTP 专用的服务声明头，得到 SSH 友好的引用广告。
fn strip_service_header(advertisement: &[u8]) -> Vec<u8> {
    if advertisement.len() < 8 {
        return advertisement.to_vec();
    }

    let Ok(length_text) = std::str::from_utf8(&advertisement[..4]) else {
        return advertisement.to_vec();
    };
    let Ok(length) = usize::from_str_radix(length_text, 16) else {
        return advertisement.to_vec();
    };

    if length >= 4
        && advertisement.len() >= length + 4
        && &advertisement[length..length + 4] == b"0000"
    {
        return advertisement[length + 4..].to_vec();
    }

    advertisement.to_vec()
}

/// 读取 upload-pack 请求并返回 pack。
async fn run_upload_pack(
    channel: Channel<Msg>,
    state: AppState,
    repository: Repository,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let path = state.repos.repo_path(&repository);
    let backend = GitBackend::new(path.clone());

    let advertisement = strip_service_header(&backend.advertise_refs()?);
    let (mut read_half, write_half) = channel.split();
    write_half.data_bytes(advertisement).await?;

    let mut raw = Vec::new();
    let mut cursor = 0usize;
    let mut saw_want = false;
    let mut saw_wants_flush = false;
    let mut done = false;
    let mut empty_request = false;

    while !done && !empty_request {
        while let Some(frame) = next_frame(&raw, &mut cursor) {
            match frame {
                Frame::Flush => {
                    if !saw_wants_flush {
                        saw_wants_flush = true;
                        // 空仓库的客户端只发送一个 flush，随后等待服务端结束。
                        empty_request = !saw_want;
                    } else if !done {
                        // 不保存任何 have，统一回复 NAK，客户端会继续直到 done。
                        write_half.data_bytes(pktline::encode(b"NAK\n")).await?;
                    }
                }
                Frame::Data(payload) => {
                    let line = payload.strip_suffix(b"\n").unwrap_or(payload);
                    if line.starts_with(b"want ") {
                        saw_want = true;
                    }
                    if line == b"done" {
                        done = true;
                    }
                }
            }
        }

        if done || empty_request {
            break;
        }

        match read_half.wait().await {
            Some(ChannelMsg::Data { data }) => raw.extend_from_slice(&data),
            Some(ChannelMsg::Eof) | Some(ChannelMsg::Close) | None => break,
            _ => {}
        }
    }

    let mut request = UploadPackRequest::parse(&raw)?;
    if request.wants.is_empty() {
        write_half.eof().await?;
        write_half.exit_status(0).await?;
        write_half.close().await?;
        return Ok(());
    }

    // 过滤客户端声明的 have，避免本地不存在的对象影响提交遍历。
    if let Ok(repo) = gix::open(&path) {
        request.haves.retain(|oid| repo.find_object(*oid).is_ok());
    }

    let pack = backend.upload_pack(&request).await?;
    write_half.data(pack).await?;
    write_half.eof().await?;
    write_half.exit_status(0).await?;
    write_half.close().await?;
    Ok(())
}

/// 接收 receive-pack 请求，落盘后返回状态报告。
async fn run_receive_pack(
    channel: Channel<Msg>,
    state: AppState,
    repository: Repository,
    pusher: User,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let path = state.repos.repo_path(&repository);
    let backend = GitBackend::new(path.clone());
    // 推送前记录引用快照，成功后据此找出本次新增提交的作者邮箱。
    let before = crate::git::GitBrowser::references_snapshot(&path).ok();

    let advertisement = backend.advertise_receive_refs()?;
    let (mut read_half, write_half) = channel.split();
    write_half.data_bytes(advertisement).await?;

    // 把通道读端桥接为 AsyncRead，交给 gitserver 流式解析 pack。
    let (mut writer, reader) = tokio::io::duplex(64 * 1024);
    let pump = tokio::spawn(async move {
        loop {
            match read_half.wait().await {
                Some(ChannelMsg::Data { data }) => {
                    if writer.write_all(&data).await.is_err() {
                        break;
                    }
                }
                Some(ChannelMsg::Eof) | Some(ChannelMsg::Close) | None => break,
                _ => {}
            }
        }
        let _ = writer.shutdown().await;
    });

    let report = backend.receive_pack(reader).await;
    pump.abort();

    let report = report?;
    write_half.data_bytes(report).await?;
    write_half.eof().await?;
    write_half.exit_status(0).await?;
    write_half.close().await?;

    if let Some(before) = before.as_ref() {
        match crate::git::GitBrowser::added_author_emails(&path, before, 20) {
            Ok(emails) => match state.auth.bind_push_emails(&pusher, &emails, 5) {
                Ok(bound) if bound > 0 => {
                    tracing::info!(user = %pusher.username, bound, "推送邮箱已自动绑定");
                }
                Ok(_) => {}
                Err(error) => {
                    tracing::warn!(%error, user = %pusher.username, "推送邮箱自动绑定失败");
                }
            },
            Err(error) => tracing::warn!(%error, "推送新增提交解析失败"),
        }
    }

    if let Err(error) = state.repos.mark_pushed(&repository) {
        tracing::warn!(%error, "推送后更新时间戳失败");
    }

    Ok(())
}

/// 已解析的 pkt-line 帧。
enum Frame<'a> {
    /// 数据帧。
    Data(&'a [u8]),
    /// 刷新帧。
    Flush,
}

/// 从缓冲区游标读取一个完整 pkt-line 帧，数据不足时返回 `None`。
fn next_frame<'a>(buffer: &'a [u8], cursor: &mut usize) -> Option<Frame<'a>> {
    let start = *cursor;
    if buffer.len() < start + 4 {
        return None;
    }

    let length_text = std::str::from_utf8(&buffer[start..start + 4]).ok()?;
    let length = usize::from_str_radix(length_text, 16).ok()?;

    if length == 0 {
        *cursor = start + 4;
        return Some(Frame::Flush);
    }

    if length < 4 || buffer.len() < start + length {
        return None;
    }

    let payload = &buffer[start + 4..start + length];
    *cursor = start + length;
    Some(Frame::Data(payload))
}
