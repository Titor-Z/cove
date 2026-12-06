# Changelog

本文件只保留最新版本发布内容，供 GitHub Actions 发布 release 使用。

## [0.7.0] - 2026-12-06

### 更名

- 项目由 forge 更名为 COVE。界面品牌、页面标题、许可证署名与服务日志同步更新。
- 环境变量前缀由 `FORGE_` 改为 `COVE_`，数据文件名由 `forge.nodb` 改为 `cove.nodb`，会话 Cookie 由 `forge_session` 改为 `cove_session`。
- 升级方式：把数据目录中的 `forge.nodb` 重命名为 `cove.nodb`；启动参数与部署脚本里的 `FORGE_*` 变量改为 `COVE_*`。旧会话不再有效，升级后需重新登录。

### 新增

- 提供 `Dockerfile` 与 `docker-compose.yml`，构建与运行合一的单镜像：运行层是 Alpine，只放一个静态二进制，不执行包管理器、运行时不联网。
- 新增 `.env.example`，集中说明端口映射、对外地址、SSH 端口与镜像源配置。
- 镜像内置 `COVE_SSH_BIND=0.0.0.0:2222`，容器端口映射可直接转发 SSH，不必额外传变量。
- `vendor/nodblite` 收入仓库，构建过程不依赖外部仓库。

### 修复

- `COVE_SSH_URL` 留空或只填空白时按未设置处理，回到按 `COVE_BASE_URL` 推导，修复容器部署传入空变量得到空 SSH 地址的问题。

### 文档

- README 增加「Docker run（不用 compose）」小节，列出对外地址类变量的必填原因。
- 配置表补充 `COVE_BASE_URL`、`COVE_SSH_BIND`、`COVE_SSH_URL` 的取值语义，明确 SSH 地址中的端口写宿主机映射端口。
- SSH 说明补充：认证只认公钥指纹，地址中的用户名是固定占位符，公钥在个人资料页登记。
- 反向代理示例补齐 `client_max_body_size 0`、`proxy_http_version 1.1`、`Connection ""` 与超时设置，并给出 Nginx Proxy Manager 旧版本在 Custom Locations 中的写法。
- 新增常见问题：clone 地址显示内网地址、推送返回 413、SSH 公钥认证失败。
