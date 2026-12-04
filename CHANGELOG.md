# Changelog

本文件只保留最新版本发布内容，供 GitHub Actions 发布 release 使用。

## [0.6.1] - 2026-12-05

### 修复

- 修复增量推送返回 HTTP 400 的问题。客户端推送的 thin pack 使用 ref-delta 引用服务端已有对象，服务端此前未提供这些对象的查找入口，导致第二次及之后的推送失败。
- 通过本地补丁版 `gitserver-core` 向 gix-pack 传入仓库，用于解析 thin pack 的外部基对象，首次全量推送与后续增量推送均可用。
