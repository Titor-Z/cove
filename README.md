# forge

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
./target/release/forge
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

SSH 服务默认监听 `127.0.0.1:2222`，首次启动会在数据目录生成主机密钥。

## 配置

| 环境变量 | 默认值 | 说明 |
| --- | --- | --- |
| `FORGE_DATA` | `./data` | 数据目录，保存 `forge.nodb` 与裸仓库 |
| `FORGE_BIND` | `127.0.0.1:3000` | HTTP 监听地址 |
| `FORGE_BASE_URL` | `http://<FORGE_BIND>` | 对外访问地址，用于生成 clone URL |
| `FORGE_SSH_BIND` | `127.0.0.1:2222` | SSH 监听地址，设为 `off`、`none` 或 `disable` 关闭 |
| `FORGE_SSH_URL` | 根据 `FORGE_BASE_URL` 推导 | 对外 SSH 克隆基地址 |
| `RUST_LOG` | `forge=info,tower_http=info` | 日志过滤规则 |

## 数据布局

```text
data/
├── forge.nodb                  # nodblite 数据库：用户、仓库元数据、Token、SSH 公钥、会话、审计日志、头像与站点设置
├── ssh_host_ed25519_key        # SSH 主机私钥，首次启动自动生成
└── git/
    └── <owner>/<repo>.git/     # 裸仓库
```

数据库文件由单进程独占，同一 `FORGE_DATA` 只能启动一个 forge 实例。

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
