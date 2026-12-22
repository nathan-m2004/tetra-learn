#!/usr/bin/env bash
set -euo pipefail

export PATH="$HOME/.cargo/bin:$PATH"

cargo clippy --workspace --all-targets -- -D warnings
cargo test -p tetra-core
wasm-pack build crates/web --target web --out-dir ../../web/pkg --release

rm -rf dist
mkdir -p dist/pkg
cp web/index.html web/style.css web/worker.js dist/
cp web/pkg/tetra_web.js web/pkg/tetra_web_bg.wasm dist/pkg/

echo "=== Build dist/ pronto ==="
ls -lh dist/ dist/pkg/
echo -n "WASM gzipped bytes: "
gzip -c dist/pkg/tetra_web_bg.wasm | wc -c
