#!/bin/sh
# Build the browser client. WebGL2 is the default. Pass `webgpu` for the other backend.
set -eu
cd "$(dirname "$0")/.."
features=web
if [ "${1:-}" = "webgpu" ]; then
  features=web,webgpu
fi
rustup target add wasm32-unknown-unknown
cargo build --locked --release --target wasm32-unknown-unknown \
  --no-default-features --features "$features" \
  --bin open-strike
mkdir -p web/dist
wasm-bindgen --out-name open-strike --out-dir web/dist --target web \
  target/wasm32-unknown-unknown/release/open-strike.wasm
cp web/index.html web/dist/index.html
# The client fetches /assets/... from the same origin as the page.
ln -sfn ../../assets web/dist/assets
echo "Browser client is in web/dist. Serve that directory with any static server that follows symlinks."
