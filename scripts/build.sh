#!/usr/bin/env bash
# 构建 forge 单二进制：先构建前端，再由 rust-embed 嵌入。
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

echo "[1/2] 构建前端 (Svelte + Tailwind + Vite)"
(cd web && bun install --frozen-lockfile && bun run build)

echo "[2/2] 编译单二进制"
cargo build --release --bin forge

echo
echo "完成: target/release/forge"
ls -lh target/release/forge
