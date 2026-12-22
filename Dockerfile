# Stage 1: Build optimized WASM bundle
FROM rust:1-slim-bookworm AS builder

RUN apt-get update \
    && apt-get install -y --no-install-recommends curl ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && rustup target add wasm32-unknown-unknown \
    && curl https://drager.github.io/wasm-pack/installer/init.sh -sSf | sh

WORKDIR /app
COPY Cargo.toml ./
COPY crates ./crates
COPY web ./web

RUN wasm-pack build crates/web --target web --out-dir ../../web/pkg --release

# Stage 2: Minimal static runtime (~45MB image, ~4MB RAM)
FROM nginx:1.27-alpine

COPY docker/nginx.conf /etc/nginx/conf.d/default.conf
COPY --from=builder /app/web/index.html /app/web/style.css /app/web/worker.js /usr/share/nginx/html/
COPY --from=builder /app/web/pkg/tetra_web.js /app/web/pkg/tetra_web_bg.wasm /usr/share/nginx/html/pkg/

EXPOSE 80

HEALTHCHECK --interval=30s --timeout=3s --start-period=5s --retries=3 \
    CMD wget -qO- http://127.0.0.1/health || exit 1
