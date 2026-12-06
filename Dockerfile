# 仅面向 linux/amd64。构建全部在容器内完成，运行层不装任何软件包、不访问网络。

ARG RUST_IMAGE=rust:1-slim
ARG NODE_IMAGE=node:26-alpine
ARG RUNTIME_IMAGE=alpine:3.20

# 阶段一：前端产物，rust-embed 在编译期读取 web/dist。
FROM ${NODE_IMAGE} AS web
# npm 镜像，可换成 https://registry.npmjs.org。
ARG NPM_REGISTRY=https://registry.npmmirror.com
WORKDIR /app/web
COPY web/package.json web/package-lock.json ./
RUN npm ci --registry="${NPM_REGISTRY}"
COPY web/ ./
RUN npm run build

# 阶段二：编译 musl 静态二进制，产物可直接在 Alpine 运行。
FROM ${RUST_IMAGE} AS builder
# 全部可换回官方源：deb.debian.org / sparse+https://index.crates.io/
ARG APT_MIRROR=mirrors.ustc.edu.cn
ARG CARGO_REGISTRY=sparse+https://rsproxy.cn/index/
ARG RUSTUP_DIST_SERVER=https://rsproxy.cn
ARG RUSTUP_UPDATE_ROOT=https://rsproxy.cn/rustup

ENV CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER=cc \
    RUSTUP_DIST_SERVER=${RUSTUP_DIST_SERVER} \
    RUSTUP_UPDATE_ROOT=${RUSTUP_UPDATE_ROOT}

# musl 静态库由 Rust 自带；只用 cc 做最终链接，不要用 musl-gcc，
# 否则产物会变成依赖 Alpine libc 的动态 PIE，运行即崩溃。
RUN sed -i "s|deb.debian.org|${APT_MIRROR}|g" /etc/apt/sources.list.d/debian.sources \
 && apt-get update \
 && apt-get install -y --no-install-recommends cmake perl pkg-config musl-dev git \
 && rm -rf /var/lib/apt/lists/*

RUN rustup target add x86_64-unknown-linux-musl

RUN mkdir -p "${CARGO_HOME}" && cat > "${CARGO_HOME}/config.toml" <<EOF
[source.crates-io]
replace-with = "mirror"

[source.mirror]
registry = "${CARGO_REGISTRY}"

[net]
git-fetch-with-cli = true
EOF

WORKDIR /app
# 依赖与源码分开拷贝，源码改动可复用依赖层缓存。
COPY Cargo.toml Cargo.lock ./
COPY vendor/ vendor/
COPY src/ src/
COPY --from=web /app/web/dist web/dist

RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/local/cargo/git \
    --mount=type=cache,target=/app/target \
    cargo build --release --target x86_64-unknown-linux-musl --bin cove \
 && cp target/x86_64-unknown-linux-musl/release/cove /usr/local/bin/cove

# 阶段三：运行层。只放二进制，无 apk、无证书、无包管理器调用。
FROM ${RUNTIME_IMAGE} AS runtime

RUN addgroup -g 1000 cove \
 && adduser -D -u 1000 -G cove cove \
 && mkdir -p /data \
 && chown 1000:1000 /data

COPY --from=builder /usr/local/bin/cove /usr/local/bin/cove

ENV COVE_DATA=/data \
    COVE_BIND=0.0.0.0:3000 \
    COVE_SSH_BIND=0.0.0.0:2222 \
    COVE_PORT=3000

WORKDIR /data
USER 1000:1000
EXPOSE 3000 2222
VOLUME ["/data"]

HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
  CMD wget -q -O /dev/null "http://127.0.0.1:${COVE_PORT}/api/health" || exit 1

STOPSIGNAL SIGTERM
ENTRYPOINT ["/usr/local/bin/cove"]
