#!/usr/bin/env bash
# forge 后端端到端冒烟测试。
#
# 在临时目录与独立端口启动服务，验证注册、仓库、Token、Git 推送、
# 代码浏览、私有仓库鉴权、管理员控制台、仓库删除与重启恢复。
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

PORT="${FORGE_SMOKE_PORT:-34123}"
SSH_PORT="${FORGE_SMOKE_SSH_PORT:-$((PORT + 1))}"
BASE="http://127.0.0.1:${PORT}"
WORK="$(mktemp -d "${TMPDIR:-/tmp}/forge-smoke.XXXXXX")"
COOKIE="$WORK/cookies.txt"
LOG="$WORK/server.log"
PID=""

# 固定 git 环境，避免本机全局配置影响测试。
export GIT_CONFIG_GLOBAL=/dev/null
export GIT_CONFIG_NOSYSTEM=1
export GIT_TERMINAL_PROMPT=0
GIT_OVERRIDE=(-c protocol.https.allow=always -c protocol.http.allow=always)

# 输出步骤名称。
step() {
  printf '\n[%s] %s\n' "$1" "$2"
}

# 断言字符串包含指定内容。
expect_contains() {
  local haystack="$1"
  local needle="$2"
  local label="$3"
  if [[ "$haystack" != *"$needle"* ]]; then
    echo "断言失败 [$label]: 缺少 $needle" >&2
    exit 1
  fi
}

# 启动服务并等待健康检查通过。
start_server() {
  FORGE_DATA="$WORK/data" FORGE_BIND="127.0.0.1:${PORT}" \
    FORGE_SSH_BIND="127.0.0.1:${SSH_PORT}" RUST_LOG=error \
    ./target/debug/forge >"$LOG" 2>&1 &
  PID=$!

  for _ in $(seq 1 50); do
    if curl -fsS "$BASE/api/health" >/dev/null 2>&1; then
      return 0
    fi
    sleep 0.2
  done

  echo "服务启动失败，日志如下：" >&2
  cat "$LOG" >&2
  exit 1
}

# 停止服务。
stop_server() {
  if [[ -n "$PID" ]] && kill -0 "$PID" 2>/dev/null; then
    kill "$PID" 2>/dev/null || true
    wait "$PID" 2>/dev/null || true
  fi
  PID=""
}

# 退出时清理进程与临时目录。
cleanup() {
  stop_server
  rm -rf "$WORK"
}
trap cleanup EXIT

step 1 "编译 debug 二进制"
cargo build --quiet --bin forge

step 2 "启动服务"
start_server

step 3 "注册首个用户"
curl -fsS -c "$COOKIE" -X POST "$BASE/api/auth/register" \
  -H 'content-type: application/json' \
  -d '{"username":"smoke","password":"smoke-pass-123"}' >/dev/null

step 4 "创建公开仓库"
CREATE_REPO=$(curl -fsS -b "$COOKIE" -X POST "$BASE/api/repos" \
  -H 'content-type: application/json' \
  -d '{"name":"demo","description":" smoke ","visibility":"public"}')
expect_contains "$CREATE_REPO" '"name":"demo"' '创建仓库'

step 5 "签发访问令牌"
TOKEN_JSON=$(curl -fsS -b "$COOKIE" -X POST "$BASE/api/tokens" \
  -H 'content-type: application/json' \
  -d '{"name":"smoke"}')
TOKEN=$(python3 -c 'import json,sys; print(json.load(sys.stdin)["plain_text"])' <<<"$TOKEN_JSON")
expect_contains "$TOKEN" 'forge_' '签发令牌'

step 6 "克隆并推送首个提交"
git "${GIT_OVERRIDE[@]}" clone "$BASE/smoke/demo.git" "$WORK/demo" >/dev/null 2>&1
cd "$WORK/demo"
git remote set-url origin "http://smoke:${TOKEN}@127.0.0.1:${PORT}/smoke/demo.git"
git config user.name Smoke
git config user.email smoke@example.com
printf '# demo\n\nsmoke test\n' > README.md
git add README.md
git commit -m "initial commit" >/dev/null
git branch -M main
git "${GIT_OVERRIDE[@]}" push origin main >/dev/null 2>&1
git checkout -b feature/ui >/dev/null 2>&1
printf 'branch test\n' > note.md
git add note.md
git commit -m "branch commit" >/dev/null
git "${GIT_OVERRIDE[@]}" push origin feature/ui >/dev/null 2>&1
cd "$ROOT"

step 7 "校验浏览接口"
BRANCHES=$(curl -fsS "$BASE/api/repos/smoke/demo/branches")
expect_contains "$BRANCHES" '"name":"feature/ui"' '分支列表'
expect_contains "$BRANCHES" '"is_default":true' '默认分支'

COMMITS=$(curl -fsS "$BASE/api/repos/smoke/demo/commits?ref=feature%2Fui&limit=5")
expect_contains "$COMMITS" 'branch commit' '提交历史'

TREE=$(curl -fsS "$BASE/api/repos/smoke/demo/tree?ref=feature%2Fui")
expect_contains "$TREE" '"name":"note.md"' '目录树'

README=$(curl -fsS "$BASE/api/repos/smoke/demo/readme")
expect_contains "$README" 'smoke test' 'README'

step 8 "更新仓库设置"
UPDATED=$(curl -fsS -b "$COOKIE" -X PATCH "$BASE/api/repos/smoke/demo" \
  -H 'content-type: application/json' \
  -d '{"description":"updated description","visibility":"private"}')
expect_contains "$UPDATED" '"description":"updated description"' '更新描述'
expect_contains "$UPDATED" '"visibility":"private"' '更新可见性'

ANON_AFTER=$(curl -sS -o /dev/null -w '%{http_code}' "$BASE/api/repos/smoke/demo")
[[ "$ANON_AFTER" == "404" ]] || { echo "断言失败: 改为私有后匿名读取应返回 404，实际 $ANON_AFTER" >&2; exit 1; }

curl -fsS -b "$COOKIE" -X PATCH "$BASE/api/repos/smoke/demo" \
  -H 'content-type: application/json' \
  -d '{"visibility":"public"}' >/dev/null

step 9 "私有仓库鉴权"
curl -fsS -b "$COOKIE" -X POST "$BASE/api/repos" \
  -H 'content-type: application/json' \
  -d '{"name":"private-demo","visibility":"private"}' >/dev/null

ANON_STATUS=$(curl -sS -o /dev/null -w '%{http_code}' "$BASE/api/repos/smoke/private-demo")
[[ "$ANON_STATUS" == "404" ]] || { echo "断言失败: 匿名读取私有仓库应返回 404，实际 $ANON_STATUS" >&2; exit 1; }

git "${GIT_OVERRIDE[@]}" clone "http://smoke:${TOKEN}@127.0.0.1:${PORT}/smoke/private-demo.git" "$WORK/private" >/dev/null 2>&1

step 10 "删除仓库"
curl -fsS -b "$COOKIE" -X DELETE "$BASE/api/repos/smoke/private-demo" >/dev/null
DELETE_STATUS=$(curl -sS -o /dev/null -w '%{http_code}' -b "$COOKIE" "$BASE/api/repos/smoke/private-demo")
[[ "$DELETE_STATUS" == "404" ]] || { echo "断言失败: 删除后应返回 404，实际 $DELETE_STATUS" >&2; exit 1; }

step 11 "管理员概览与权限隔离"
OVERVIEW=$(curl -fsS -b "$COOKIE" "$BASE/api/admin/overview")
expect_contains "$OVERVIEW" '"users":1' '概览用户数'
expect_contains "$OVERVIEW" '"repositories":1' '概览仓库数'

BOB_COOKIE="$WORK/bob-cookies.txt"
curl -fsS -c "$BOB_COOKIE" -X POST "$BASE/api/auth/register" \
  -H 'content-type: application/json' \
  -d '{"username":"bob","password":"bob-pass-123"}' >/dev/null

BOB_FORBIDDEN=$(curl -sS -o /dev/null -w '%{http_code}' -b "$BOB_COOKIE" "$BASE/api/admin/overview")
[[ "$BOB_FORBIDDEN" == "403" ]] || { echo "断言失败: 普通用户访问管理接口应返回 403，实际 $BOB_FORBIDDEN" >&2; exit 1; }

USERS=$(curl -fsS -b "$COOKIE" "$BASE/api/admin/users")
expect_contains "$USERS" '"username":"bob"' '用户列表包含新用户'
BOB_ID=$(python3 -c 'import json,sys; print(next(u["id"] for u in json.load(sys.stdin) if u["username"] == "bob"))' <<<"$USERS")

step 12 "管理员权限与禁用状态"
PROMOTED=$(curl -fsS -b "$COOKIE" -X PATCH "$BASE/api/admin/users/$BOB_ID" \
  -H 'content-type: application/json' \
  -d '{"is_admin":true}')
expect_contains "$PROMOTED" '"is_admin":true' '设为管理员'

BOB_ADMIN=$(curl -sS -o /dev/null -w '%{http_code}' -b "$BOB_COOKIE" "$BASE/api/admin/overview")
[[ "$BOB_ADMIN" == "200" ]] || { echo "断言失败: 新管理员访问管理接口应返回 200，实际 $BOB_ADMIN" >&2; exit 1; }

curl -fsS -b "$COOKIE" -X PATCH "$BASE/api/admin/users/$BOB_ID" \
  -H 'content-type: application/json' \
  -d '{"is_admin":false}' >/dev/null

BOB_REVOKED=$(curl -sS -o /dev/null -w '%{http_code}' -b "$BOB_COOKIE" "$BASE/api/admin/overview")
[[ "$BOB_REVOKED" == "403" ]] || { echo "断言失败: 取消管理员后应返回 403，实际 $BOB_REVOKED" >&2; exit 1; }

BOB_TOKEN_JSON=$(curl -fsS -b "$BOB_COOKIE" -X POST "$BASE/api/tokens" \
  -H 'content-type: application/json' \
  -d '{"name":"bob-smoke"}')
BOB_TOKEN=$(python3 -c 'import json,sys; print(json.load(sys.stdin)["plain_text"])' <<<"$BOB_TOKEN_JSON")

curl -fsS -b "$BOB_COOKIE" -X POST "$BASE/api/repos" \
  -H 'content-type: application/json' \
  -d '{"name":"bob-demo","visibility":"private"}' >/dev/null

git "${GIT_OVERRIDE[@]}" ls-remote "http://bob:${BOB_TOKEN}@127.0.0.1:${PORT}/bob/bob-demo.git" >/dev/null 2>&1 \
  || { echo "断言失败: 禁用前的 Token 应可访问私有仓库" >&2; exit 1; }

SELF_ADMIN=$(curl -sS -o /dev/null -w '%{http_code}' -b "$COOKIE" -X PATCH "$BASE/api/admin/users/$(python3 -c 'import json,sys; print(next(u["id"] for u in json.load(sys.stdin) if u["username"] == "smoke"))' <<<"$USERS")" \
  -H 'content-type: application/json' \
  -d '{"is_admin":false}')
[[ "$SELF_ADMIN" == "400" ]] || { echo "断言失败: 管理员取消自己的权限应返回 400，实际 $SELF_ADMIN" >&2; exit 1; }

DISABLED=$(curl -fsS -b "$COOKIE" -X PATCH "$BASE/api/admin/users/$BOB_ID" \
  -H 'content-type: application/json' \
  -d '{"is_disabled":true}')
expect_contains "$DISABLED" '"is_disabled":true' '禁用用户'

BOB_LOGIN=$(curl -sS -o /dev/null -w '%{http_code}' -X POST "$BASE/api/auth/login" \
  -H 'content-type: application/json' \
  -d '{"username":"bob","password":"bob-pass-123"}')
[[ "$BOB_LOGIN" == "403" ]] || { echo "断言失败: 禁用账号登录应返回 403，实际 $BOB_LOGIN" >&2; exit 1; }

BOB_SESSION=$(curl -sS -o /dev/null -w '%{http_code}' -b "$BOB_COOKIE" "$BASE/api/tokens")
[[ "$BOB_SESSION" == "401" ]] || { echo "断言失败: 禁用后原会话应失效，实际 $BOB_SESSION" >&2; exit 1; }

if git "${GIT_OVERRIDE[@]}" ls-remote "http://bob:${BOB_TOKEN}@127.0.0.1:${PORT}/bob/bob-demo.git" >/dev/null 2>&1; then
  echo "断言失败: 禁用后 Token 不应可访问私有仓库" >&2
  exit 1
fi

curl -fsS -b "$COOKIE" -X PATCH "$BASE/api/admin/users/$BOB_ID" \
  -H 'content-type: application/json' \
  -d '{"is_disabled":false}' >/dev/null

BOB_OLD_SESSION=$(curl -sS -o /dev/null -w '%{http_code}' -b "$BOB_COOKIE" "$BASE/api/tokens")
[[ "$BOB_OLD_SESSION" == "401" ]] || { echo "断言失败: 启用后旧会话不应恢复，实际 $BOB_OLD_SESSION" >&2; exit 1; }

curl -fsS -X POST "$BASE/api/auth/login" -c "$BOB_COOKIE" \
  -H 'content-type: application/json' \
  -d '{"username":"bob","password":"bob-pass-123"}' >/dev/null

git "${GIT_OVERRIDE[@]}" ls-remote "http://bob:${BOB_TOKEN}@127.0.0.1:${PORT}/bob/bob-demo.git" >/dev/null 2>&1 \
  || { echo "断言失败: 启用后 Token 应恢复可用" >&2; exit 1; }

step 13 "管理员仓库列表与删除"
ADMIN_REPOS=$(curl -fsS -b "$COOKIE" "$BASE/api/admin/repos")
expect_contains "$ADMIN_REPOS" '"name":"bob-demo"' '管理员可见他人私有仓库'

curl -fsS -b "$COOKIE" -X DELETE "$BASE/api/admin/repos/bob/bob-demo" >/dev/null
ADMIN_DELETE=$(curl -sS -o /dev/null -w '%{http_code}' -b "$BOB_COOKIE" "$BASE/api/repos/bob/bob-demo")
[[ "$ADMIN_DELETE" == "404" ]] || { echo "断言失败: 管理员删除后应返回 404，实际 $ADMIN_DELETE" >&2; exit 1; }

AUDIT=$(curl -fsS -b "$COOKIE" "$BASE/api/admin/audit?limit=20")
expect_contains "$AUDIT" '"action":"user.promote"' '审计：提升管理员'
expect_contains "$AUDIT" '"action":"user.disable"' '审计：禁用用户'
expect_contains "$AUDIT" '"action":"user.enable"' '审计：启用用户'
expect_contains "$AUDIT" '"action":"repo.delete"' '审计：删除仓库'

step 14 "站点设置与默认可见性"
META=$(curl -fsS "$BASE/api/meta")
expect_contains "$META" '"registration_enabled":true' '默认开放注册'
expect_contains "$META" '"default_visibility":"private"' '默认私有可见性'
expect_contains "$META" '"version":"' '元信息版本号'

SETTINGS=$(curl -fsS -b "$COOKIE" -X PATCH "$BASE/api/admin/settings" \
  -H 'content-type: application/json' \
  -d '{"default_visibility":"public"}')
expect_contains "$SETTINGS" '"default_visibility":"public"' '修改默认可见性'

DEFAULT_REPO=$(curl -fsS -b "$COOKIE" -X POST "$BASE/api/repos" \
  -H 'content-type: application/json' \
  -d '{"name":"default-vis"}')
expect_contains "$DEFAULT_REPO" '"visibility":"public"' '创建仓库使用默认可见性'
curl -fsS -b "$COOKIE" -X DELETE "$BASE/api/repos/smoke/default-vis" >/dev/null

SETTINGS_AUDIT=$(curl -fsS -b "$COOKIE" "$BASE/api/admin/audit?limit=5")
expect_contains "$SETTINGS_AUDIT" '"action":"settings.update"' '审计：系统设置'

step 15 "关闭与恢复注册"
curl -fsS -b "$COOKIE" -X PATCH "$BASE/api/admin/settings" \
  -H 'content-type: application/json' \
  -d '{"registration_enabled":false}' >/dev/null

META_CLOSED=$(curl -fsS "$BASE/api/meta")
expect_contains "$META_CLOSED" '"registration_enabled":false' '元信息反映关闭注册'

CLOSED_STATUS=$(curl -sS -o "$WORK/closed.json" -w '%{http_code}' -X POST "$BASE/api/auth/register" \
  -H 'content-type: application/json' \
  -d '{"username":"charlie","password":"charlie-pass-123"}')
[[ "$CLOSED_STATUS" == "403" ]] || { echo "断言失败: 关闭注册后注册应返回 403，实际 $CLOSED_STATUS" >&2; exit 1; }
expect_contains "$(cat "$WORK/closed.json")" 'registration_closed' '关闭注册错误码'

BOB_RELOGIN=$(curl -sS -o /dev/null -w '%{http_code}' -X POST "$BASE/api/auth/login" \
  -H 'content-type: application/json' \
  -d '{"username":"bob","password":"bob-pass-123"}')
[[ "$BOB_RELOGIN" == "200" ]] || { echo "断言失败: 关闭注册不影响已有账号登录，实际 $BOB_RELOGIN" >&2; exit 1; }

curl -fsS -b "$COOKIE" -X PATCH "$BASE/api/admin/settings" \
  -H 'content-type: application/json' \
  -d '{"registration_enabled":true}' >/dev/null

curl -fsS -X POST "$BASE/api/auth/register" \
  -H 'content-type: application/json' \
  -d '{"username":"charlie","password":"charlie-pass-123"}' >/dev/null

step 16 "用户头像"
ME_INITIAL=$(curl -fsS -b "$COOKIE" "$BASE/api/auth/me")
expect_contains "$ME_INITIAL" '"kind":"initials"' '默认首字母头像'

GENERATED=$(curl -fsS -b "$COOKIE" -X PATCH "$BASE/api/profile/avatar" \
  -H 'content-type: application/json' \
  -d '{"kind":"generated","style":"bottts","seed":"smoke-seed"}')
expect_contains "$GENERATED" '"kind":"generated"' '保存生成头像'
expect_contains "$GENERATED" '"style":"bottts"' '生成头像风格'

BAD_STYLE=$(curl -sS -o /dev/null -w '%{http_code}' -b "$COOKIE" -X PATCH "$BASE/api/profile/avatar" \
  -H 'content-type: application/json' \
  -d '{"kind":"generated","style":"unknown","seed":"x"}')
[[ "$BAD_STYLE" == "400" ]] || { echo "断言失败: 未知头像风格应返回 400，实际 $BAD_STYLE" >&2; exit 1; }

BAD_SEED=$(curl -sS -o /dev/null -w '%{http_code}' -b "$COOKIE" -X PATCH "$BASE/api/profile/avatar" \
  -H 'content-type: application/json' \
  -d '{"kind":"generated","style":"bottts","seed":""}')
[[ "$BAD_SEED" == "400" ]] || { echo "断言失败: 空头像种子应返回 400，实际 $BAD_SEED" >&2; exit 1; }

OPTIONED=$(curl -fsS -b "$COOKIE" -X PATCH "$BASE/api/profile/avatar" \
  -H 'content-type: application/json' \
  -d '{"kind":"generated","style":"avataaars","seed":"smoke-options","options":{"top":"shortRound","eyes":"happy","hairColor":"2c1b18","backgroundColor":"ffe4e6"}}')
expect_contains "$OPTIONED" '"style":"avataaars"' '扩展风格头像'
expect_contains "$OPTIONED" '"top":"shortRound"' '保存头像细节选项'
expect_contains "$OPTIONED" '"backgroundColor":"ffe4e6"' '保存头像背景色'

BAD_OPTION=$(curl -sS -o /dev/null -w '%{http_code}' -b "$COOKIE" -X PATCH "$BASE/api/profile/avatar" \
  -H 'content-type: application/json' \
  -d '{"kind":"generated","style":"bottts","seed":"x","options":{"evil":"x"}}')
[[ "$BAD_OPTION" == "400" ]] || { echo "断言失败: 未知头像选项应返回 400，实际 $BAD_OPTION" >&2; exit 1; }

BAD_STYLE_OPTION=$(curl -sS -o /dev/null -w '%{http_code}' -b "$COOKIE" -X PATCH "$BASE/api/profile/avatar" \
  -H 'content-type: application/json' \
  -d '{"kind":"generated","style":"bottts","seed":"x","options":{"hair":"short01"}}')
[[ "$BAD_STYLE_OPTION" == "400" ]] || { echo "断言失败: 与风格不匹配的选项应返回 400，实际 $BAD_STYLE_OPTION" >&2; exit 1; }

BAD_COLOR=$(curl -sS -o /dev/null -w '%{http_code}' -b "$COOKIE" -X PATCH "$BASE/api/profile/avatar" \
  -H 'content-type: application/json' \
  -d '{"kind":"generated","style":"bottts","seed":"x","options":{"backgroundColor":"red"}}')
[[ "$BAD_COLOR" == "400" ]] || { echo "断言失败: 非十六进制头像颜色应返回 400，实际 $BAD_COLOR" >&2; exit 1; }

BAD_VALUE=$(curl -sS -o /dev/null -w '%{http_code}' -b "$COOKIE" -X PATCH "$BASE/api/profile/avatar" \
  -H 'content-type: application/json' \
  -d '{"kind":"generated","style":"bottts","seed":"x","options":{"top":"<script>alert(1)</script>"}}')
[[ "$BAD_VALUE" == "400" ]] || { echo "断言失败: 非法头像选项值应返回 400，实际 $BAD_VALUE" >&2; exit 1; }

UPLOADED=$(curl -fsS -b "$COOKIE" -X PATCH "$BASE/api/profile/avatar" \
  -H 'content-type: application/json' \
  -d '{"kind":"upload","data_url":"data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+/p9sAAAAASUVORK5CYII="}')
expect_contains "$UPLOADED" '"kind":"upload"' '保存上传头像'
AVATAR_URL=$(python3 -c 'import json,sys; print(json.load(sys.stdin)["avatar"]["url"])' <<<"$UPLOADED")
AVATAR_TYPE=$(curl -fsS -o /dev/null -w '%{content_type}' "$BASE$AVATAR_URL")
[[ "$AVATAR_TYPE" == "image/png" ]] || { echo "断言失败: 上传头像类型应为 image/png，实际 $AVATAR_TYPE" >&2; exit 1; }

BAD_UPLOAD=$(curl -sS -o /dev/null -w '%{http_code}' -b "$COOKIE" -X PATCH "$BASE/api/profile/avatar" \
  -H 'content-type: application/json' \
  -d '{"kind":"upload","data_url":"data:image/svg+xml;base64,PHN2Zy8+"}')
[[ "$BAD_UPLOAD" == "400" ]] || { echo "断言失败: SVG 头像应被拒绝，实际 $BAD_UPLOAD" >&2; exit 1; }

curl -fsS -b "$COOKIE" -X PATCH "$BASE/api/profile/avatar" \
  -H 'content-type: application/json' \
  -d '{"kind":"initials"}' >/dev/null
OLD_AVATAR=$(curl -sS -o /dev/null -w '%{http_code}' "$BASE$AVATAR_URL")
[[ "$OLD_AVATAR" == "404" ]] || { echo "断言失败: 恢复默认后旧上传头像应返回 404，实际 $OLD_AVATAR" >&2; exit 1; }

curl -fsS -b "$COOKIE" -X PATCH "$BASE/api/profile/avatar" \
  -H 'content-type: application/json' \
  -d '{"kind":"generated","style":"adventurer","seed":"persist-seed","options":{"hair":"long20","hairColor":"ac6511"}}' >/dev/null

step 17 "主题偏好"
ME_THEME=$(curl -fsS -b "$COOKIE" "$BASE/api/auth/me")
expect_contains "$ME_THEME" '"theme":"auto"' '默认自动主题'

THEME_DARK=$(curl -fsS -b "$COOKIE" -X PATCH "$BASE/api/profile/theme" \
  -H 'content-type: application/json' \
  -d '{"theme":"dark"}')
expect_contains "$THEME_DARK" '"theme":"dark"' '保存暗色主题'

ME_DARK=$(curl -fsS -b "$COOKIE" "$BASE/api/auth/me")
expect_contains "$ME_DARK" '"theme":"dark"' '主题偏好回读'

step 18 "SSH 公钥与 Git 传输"
META_SSH=$(curl -fsS "$BASE/api/meta")
expect_contains "$META_SSH" '"ssh_enabled":true' '元信息启用 SSH'
expect_contains "$META_SSH" '"ssh_url":"ssh://' '元信息 SSH 地址'

SSH_DIR="$WORK/ssh"
mkdir -p "$SSH_DIR"
ssh-keygen -t ed25519 -N '' -f "$SSH_DIR/id" -q
SSH_KEY=$(cat "$SSH_DIR/id.pub")
SSH_ADD=$(python3 -c 'import json,sys; print(json.dumps({"name":"smoke-ssh","public_key":sys.argv[1]}))' "$SSH_KEY")

ADDED_KEY=$(curl -fsS -b "$COOKIE" -X POST "$BASE/api/profile/ssh-keys" \
  -H 'content-type: application/json' \
  --data-binary "$SSH_ADD")
expect_contains "$ADDED_KEY" '"key_type":"ssh-ed25519"' 'SSH 公钥算法'
expect_contains "$ADDED_KEY" '"fingerprint":"SHA256:' 'SSH 公钥指纹'
SSH_KEY_ID=$(python3 -c 'import json,sys; print(json.load(sys.stdin)["id"])' <<<"$ADDED_KEY")

DUPLICATE_KEY=$(curl -sS -o /dev/null -w '%{http_code}' -b "$COOKIE" -X POST "$BASE/api/profile/ssh-keys" \
  -H 'content-type: application/json' \
  --data-binary "$SSH_ADD")
[[ "$DUPLICATE_KEY" == "409" ]] || { echo "断言失败: 重复公钥应返回 409，实际 $DUPLICATE_KEY" >&2; exit 1; }

SSH_KEYS=$(curl -fsS -b "$COOKIE" "$BASE/api/profile/ssh-keys")
expect_contains "$SSH_KEYS" '"name":"smoke-ssh"' 'SSH 公钥列表'

SSH_URL="ssh://git@127.0.0.1:${SSH_PORT}/smoke/demo.git"
SSH_CMD="ssh -i $SSH_DIR/id -o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null -o IdentitiesOnly=yes -o LogLevel=ERROR"

GIT_SSH_COMMAND="$SSH_CMD" git clone "$SSH_URL" "$WORK/ssh-demo" >/dev/null 2>&1 \
  || { echo "断言失败: SSH 克隆失败" >&2; exit 1; }
cd "$WORK/ssh-demo"
git config user.name Smoke
git config user.email smoke@example.com
printf 'ssh transport\n' > ssh.md
git add ssh.md
git commit -m "ssh commit" >/dev/null
GIT_SSH_COMMAND="$SSH_CMD" git push origin main >/dev/null 2>&1 \
  || { echo "断言失败: SSH 推送失败" >&2; exit 1; }
cd "$ROOT"

SSH_COMMITS=$(curl -fsS "$BASE/api/repos/smoke/demo/commits?limit=5")
expect_contains "$SSH_COMMITS" 'ssh commit' 'SSH 推送的提交'

BOB_SSH_DIR="$WORK/ssh-bob"
mkdir -p "$BOB_SSH_DIR"
ssh-keygen -t ed25519 -N '' -f "$BOB_SSH_DIR/id" -q
BOB_SSH_KEY=$(cat "$BOB_SSH_DIR/id.pub")
BOB_SSH_ADD=$(python3 -c 'import json,sys; print(json.dumps({"name":"bob-ssh","public_key":sys.argv[1]}))' "$BOB_SSH_KEY")
curl -fsS -b "$BOB_COOKIE" -X POST "$BASE/api/profile/ssh-keys" \
  -H 'content-type: application/json' \
  --data-binary "$BOB_SSH_ADD" >/dev/null
BOB_SSH_CMD="ssh -i $BOB_SSH_DIR/id -o StrictHostKeyChecking=no -o UserKnownHostsFile=/dev/null -o IdentitiesOnly=yes -o LogLevel=ERROR"

GIT_SSH_COMMAND="$BOB_SSH_CMD" git clone "$SSH_URL" "$WORK/bob-ssh-demo" >/dev/null 2>&1 \
  || { echo "断言失败: 非所有者 SSH 克隆公开仓库不应失败" >&2; exit 1; }
cd "$WORK/bob-ssh-demo"
git config user.name Bob
git config user.email bob@example.com
printf 'should fail\n' > bob.txt
git add bob.txt
git commit -m "bob ssh" >/dev/null
if GIT_SSH_COMMAND="$BOB_SSH_CMD" git push origin main >/dev/null 2>&1; then
  echo "断言失败: 非所有者不应能通过 SSH 推送" >&2
  exit 1
fi
cd "$ROOT"

curl -fsS -b "$COOKIE" -X DELETE "$BASE/api/profile/ssh-keys/$SSH_KEY_ID" >/dev/null
if GIT_SSH_COMMAND="$SSH_CMD" git ls-remote "$SSH_URL" >/dev/null 2>&1; then
  echo "断言失败: 删除公钥后不应能继续使用 SSH" >&2
  exit 1
fi

test -f "$WORK/data/ssh_host_ed25519_key" || { echo "断言失败: 未生成 SSH 主机密钥" >&2; exit 1; }

step 19 "重启后恢复"
stop_server
start_server
REPOS=$(curl -fsS -b "$COOKIE" "$BASE/api/repos")
expect_contains "$REPOS" '"name":"demo"' '重启后仓库列表'
git "${GIT_OVERRIDE[@]}" clone "$BASE/smoke/demo.git" "$WORK/demo-again" >/dev/null 2>&1

META_RESTORED=$(curl -fsS "$BASE/api/meta")
expect_contains "$META_RESTORED" '"registration_enabled":true' '重启后注册开关保留'
expect_contains "$META_RESTORED" '"default_visibility":"public"' '重启后默认可见性保留'

ME_RESTORED=$(curl -fsS -b "$COOKIE" "$BASE/api/auth/me")
expect_contains "$ME_RESTORED" '"kind":"generated"' '重启后头像保留'
expect_contains "$ME_RESTORED" '"style":"adventurer"' '重启后头像风格保留'
expect_contains "$ME_RESTORED" '"hair":"long20"' '重启后头像选项保留'
expect_contains "$ME_RESTORED" '"hairColor":"ac6511"' '重启后头像颜色保留'
expect_contains "$ME_RESTORED" '"theme":"dark"' '重启后主题保留'

GIT_SSH_COMMAND="$BOB_SSH_CMD" git ls-remote "$SSH_URL" >/dev/null 2>&1 \
  || { echo "断言失败: 重启后 SSH 公钥应继续可用" >&2; exit 1; }

echo
echo "冒烟测试通过"
