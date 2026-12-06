#!/usr/bin/env bash
# 构建 cove 单二进制：先构建前端，再由 rust-embed 嵌入。
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

echo "[1/2] 构建前端 (Svelte + Tailwind + Vite)"
(cd web && bun install --frozen-lockfile && bun run build)

echo "[2/2] 编译单二进制"
cargo build --release --bin cove

echo
echo "完成: target/release/cove"
ls -lh target/release/cove
