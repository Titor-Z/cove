# COVE

极简、单二进制的 Git 代码托管服务。后端使用 Rust，前端使用 Svelte 5 + Tailwind 4，提供 GitLab 风格的浏览界面。

- 用户名 + 密码登录，首个注册账号自动成为管理员。
- 个人访问 Token，用于 `git clone` / `fetch` / `push` 的 HTTP 鉴权。
- SSH 公钥认证：内置纯 Rust SSH 服务端，可与 HTTPS + 令牌并存完成 Git 传输。
- 全局暗色模式：自动、亮色与暗色三档，主题偏好随账号同步。
- 仓库创建、删除、公开/私有可见性，以及描述与可见性在线编辑。
- 纯 Rust 实现的 Smart HTTP 与 SSH 传输层，不依赖系统 `git` 子进程。
- 分支切换、提交历史、目录树、文件内容、README 渲染。
- 管理员控制台：实例概览、用户权限与禁用管理、全站仓库管理、审计日志。
- 系统设置：管理员可关闭注册、设置新建仓库的默认可见性。
- 头像工坊：十二种本地生成风格、可编辑种子、细节选项、背景色、上传图片裁剪，或使用用户名首字母。
- 前端构建产物内嵌进二进制，部署时只需一个文件。

## 快速开始

```bash
# 构建前端与单二进制
./scripts/build.sh

# 启动（默认数据目录 ./data，监听 127.0.0.1:3000）
./target/release/cove
```

打开 <http://127.0.0.1:3000>，注册账号后即可创建仓库。首个注册账号自动成为管理员，顶栏会出现「管理后台」入口。仓库设置页提供推送地址与首次推送命令。

```bash
git clone http://127.0.0.1:3000/<用户名>/<仓库名>.git
```

推送时使用用户名与访问令牌作为密码。令牌在页面顶部的「访问令牌」中创建，明文只显示一次。

也可以使用 SSH 克隆。先在「个人资料」中添加公钥，再执行：

```bash
git clone ssh://git@127.0.0.1:2222/<用户名>/<仓库名>.git
```

SSH 认证只认公钥指纹，地址里的 `git` 是固定占位符，不参与鉴权；没有登记公钥时会返回 `Permission denied (publickey)`。公钥指纹全站唯一，提示重复说明该公钥已绑定其他账号。

SSH 服务默认监听 `127.0.0.1:2222`，首次启动会在数据目录生成主机密钥；数据目录不变时主机指纹也不变。容器部署时地址里的端口要写宿主机映射端口，例如 `-p 3223:2222` 就写 `ssh://git@域名:3223/...`。

## 配置

| 环境变量 | 默认值 | 说明 |
| --- | --- | --- |
| `COVE_DATA` | `./data` | 数据目录，保存 `cove.nodb` 与裸仓库 |
| `COVE_BIND` | `127.0.0.1:3000` | HTTP 监听地址 |
| `COVE_BASE_URL` | `http://<COVE_BIND>` | 对外访问地址，用于生成 clone URL。域名或反代部署必须写成外部真实地址，否则页面给出的是 `0.0.0.0` 或 `127.0.0.1` 的内网地址 |
| `COVE_SSH_BIND` | `127.0.0.1:2222` | SSH 监听地址，设为 `off`、`none` 或 `disable` 关闭。容器部署必须写 `0.0.0.0:2222`，否则端口映射转发不到 |
| `COVE_SSH_URL` | 根据 `COVE_BASE_URL` 推导 | 对外 SSH 克隆基地址，填 `ssh://git@<域名>:<端口>`。端口写宿主机映射端口；留空或只填空白时按推导处理 |
| `COVE_SESSION_DAYS` | `30` | 登录会话有效天数 |
| `RUST_LOG` | `cove=info,tower_http=info` | 日志过滤规则 |

## 部署

### Docker Compose

镜像在容器内完成全部构建，运行层是 Alpine，只放一个静态二进制，不执行包管理器、不联网。

```bash
# 第一次：准备配置与数据目录
cp .env.example .env          # 按需修改端口、域名、SSH 端口
mkdir -p data && chown 1000:1000 data

docker compose build
docker compose up -d
docker compose ps             # 健康状态来自 /api/health
```

打开 `http://<服务器地址>:3000` 注册首个账号，该账号自动成为管理员。

常用操作：

```bash
# 升级：改代码后重新构建并滚动重启
docker compose build && docker compose up -d

# 看日志
docker compose logs -f

# 备份：停容器后整目录拷走即可，数据库是单文件
docker compose stop && tar czf cove-data-$(date +%F).tar.gz data && docker compose start
```

`.env` 里只改三个值就能满足大多数部署：`COVE_PORT`（HTTP 端口）、`COVE_SSH_PORT`（SSH 端口）、`COVE_BASE_URL`（对外地址）。

- 换 SSH 端口：改 `COVE_SSH_PORT`，监听地址与端口映射会一起跟着变，clone 地址自动带上新端口。
- 关闭 SSH：把 `docker-compose.yml` 里的 `COVE_SSH_BIND` 改成 `off`，并删掉 `ports` 里的 SSH 那一行。
- 数据卷属主是 1000:1000，`data/` 目录必须是这个属主，否则容器写不进去。

### Docker run（不用 compose）

不用 compose 时必须把对外地址类变量显式传入，镜像只内置了 `COVE_DATA=/data` 与 `COVE_BIND=0.0.0.0:3000`：

```bash
docker run -d --name cove --restart unless-stopped \
  -p 90:3000 -p 3223:2222 \
  -v cove_data:/data \
  -e COVE_BASE_URL=https://git.example.com \
  -e COVE_SSH_BIND=0.0.0.0:2222 \
  -e COVE_SSH_URL=ssh://git@git.example.com:3223 \
  cove:0.7.0
```

- `COVE_BASE_URL`：不传会退回 `http://0.0.0.0:3000`，页面上所有 HTTP clone 地址都会是内网地址。
- `COVE_SSH_BIND`：容器内监听地址，必须 `0.0.0.0:2222` 才能被 `-p` 转发到。
- `COVE_SSH_URL`：对外可见地址，端口写宿主映射端口（示例里宿主 3223 映射容器 2222，所以写 3223）。

改了变量需要重建容器：`docker rm -f cove` 后用新参数重新 `docker run`，数据在 `cove_data` 卷里，不会丢。

### 绑定域名与 HTTPS

`COVE_BASE_URL` 必须是外部真实地址，否则页面上给出的 clone 地址会是容器内网地址。反代只承接 HTTP，Git 走的是同一条 HTTP 通道，无需额外配置。

Caddy（自动申请证书）：

```caddyfile
git.example.com {
    reverse_proxy 127.0.0.1:3000
}
```

Nginx：

```nginx
server {
    listen 80;
    server_name git.example.com;
    client_max_body_size 0;            # Git 推送体积不设上限，缺这行 push 会 413

    location / {
        proxy_pass http://127.0.0.1:3000;
        proxy_http_version 1.1;
        proxy_set_header Connection "";  # 推送中途不断连
        proxy_set_header Host $host;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
        proxy_request_buffering off;    # 推送大仓库时避免整包缓存
        proxy_read_timeout 600s;        # 大仓库压缩耗时较长
        proxy_send_timeout 600s;
    }
}
```

Nginx Proxy Manager（没有 Advanced 页签的旧版本）：在 Proxy Host 的 Custom Locations 页签里新增一条，Location 填 `/`，Scheme / Forward Hostname / Forward Port 指向 cove，右侧文本框只写指令，默认的回环与 `Host`、`X-Forwarded-*` 请求头由 NPM 自动生成：

```nginx
client_max_body_size 0;
proxy_request_buffering off;
proxy_http_version 1.1;
proxy_set_header Connection "";
proxy_read_timeout 600s;
proxy_send_timeout 600s;
```

这段文本框里不要写 `location { }` 与 `proxy_pass`，否则会与 NPM 生成的块重复嵌套，保存时报语法错误。

此时 `.env` 里写 `COVE_BASE_URL=https://git.example.com`，SSH 克隆地址默认推导为 `ssh://git@git.example.com:2222`，可用 `COVE_SSH_URL` 覆盖（例如换成 443 端口复用或独立域名）。

反代只放行 443 时，把 `COVE_SSH_BIND` 设为 `off`，只保留 HTTPS + 令牌方式，页面会隐藏 SSH 入口。

### 裸机 systemd

```bash
sudo install -m 0755 target/release/cove /usr/local/bin/cove
sudo useradd --system --home /var/lib/cove --shell /usr/sbin/nologin cove
sudo mkdir -p /var/lib/cove && sudo chown cove:cove /var/lib/cove
```

`/etc/systemd/system/cove.service`：

```ini
[Unit]
Description=COVE
After=network-online.target
Wants=network-online.target

[Service]
User=cove
Group=cove
Environment=COVE_DATA=/var/lib/cove
Environment=COVE_BIND=0.0.0.0:3000
Environment=COVE_BASE_URL=https://git.example.com
Environment=COVE_SSH_BIND=0.0.0.0:2222
Environment=COVE_SESSION_DAYS=30
Restart=on-failure
RestartSec=3
ProtectSystem=strict
ProtectHome=true
ReadWritePaths=/var/lib/cove
NoNewPrivileges=true
PrivateTmp=true

[Install]
WantedBy=multi-user.target
```

```bash
sudo systemctl daemon-reload
sudo systemctl enable --now cove
journalctl -u cove -f
```

SSH 服务的 2222 端口需要直接对公网开放；只开放 443 时把 `COVE_SSH_BIND` 设为 `off`，仅用 HTTPS + 令牌克隆。

### 国内构建说明

- Docker Hub 本身可能需要宿主配置镜像加速：`/etc/docker/daemon.json` 里加 `registry-mirrors`，然后重启 Docker。
- 镜像内的 apt、rustup、cargo、npm 默认走国内镜像，均由 `docker-compose.yml` 的 `build.args` 控制，可用 `.env` 覆盖；切回官方源见 `.env.example` 里的注释。
- `nodblite` 已 vendor 到 `vendor/nodblite`，构建过程不需要访问 GitHub。
- 运行层不执行 `apk`，也不需要 Alpine 软件源，镜像内没有任何网络依赖。

## 常见问题

- 页面上 clone 地址显示 `0.0.0.0:3000` 或 `0.0.0.0:2222`：`COVE_BASE_URL` 未设置，HTTP 地址退回了监听地址，SSH 主机名又从它推导。设置 `COVE_BASE_URL` 为外部地址后重建容器即可，地址是每次请求现算的，不需要迁移数据。
- `git push` 报 `HTTP 413` 与 `RPC failed`：限制来自反向代理，不是 cove 本身。放开 `client_max_body_size`（或设为 `0` 不限制）后重推；过渡期可改用 SSH 推送绕过反代。
- `ssh` 克隆报 `Permission denied (publickey)`：先在个人资料页登记公钥；容器部署还要确认 `COVE_SSH_BIND=0.0.0.0:2222` 且宿主端口已映射、安全组已放行。

## 数据布局

```text
data/
├── cove.nodb                  # nodblite 数据库：用户、仓库元数据、Token、SSH 公钥、会话、审计日志、头像与站点设置
├── ssh_host_ed25519_key        # SSH 主机私钥，首次启动自动生成
└── git/
    └── <owner>/<repo>.git/     # 裸仓库
```

数据库文件由单进程独占，同一 `COVE_DATA` 只能启动一个 cove 实例。

## 项目结构

| 路径 | 职责 |
| --- | --- |
| `src/config.rs` | 环境变量配置与目录初始化 |
| `src/models/` | 用户、仓库、Token、会话模型 |
| `src/store/` | nodblite 数据访问层 |
| `src/service/` | 认证、仓库生命周期与管理员服务 |
| `src/git/browser.rs` | 基于 gix 的只读仓库浏览 |
| `src/ssh/` | 内置 SSH 服务端、主机密钥与 Git 传输通道 |
| `src/web/` | HTTP 路由、API、Git 传输与静态资源 |
| `web/` | Svelte 5 + Tailwind 4 前端 |

Git Smart HTTP 由 `gitserver-core` 与 `gitserver-http` 提供底层能力；`src/web/git_api.rs` 在外层完成多用户凭证解析与仓库权限校验。

## 开发

```bash
# 后端
cargo run

# 前端（开发服务器把 /api 代理到 127.0.0.1:3000）
cd web && bun install && bun run dev
```

前端构建产物位于 `web/dist`，通过 `rust-embed` 编译进二进制。`scripts/build.sh` 依次执行前端构建与 release 编译。

## 范围说明

当前版本聚焦代码托管的核心闭环，暂不包含：

- CI/CD（Actions / Pipeline）。
- 组织、团队与成员权限模型。
- Pull Request / Merge Request、Issue、Wiki。
- SSH 口令登录、端口转发与交互式 Shell。
- 内置 TLS。生产部署建议置于反向代理之后并启用 HTTPS。
