#!/bin/sh
set -eu
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-3}"
artifact="${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/bl_studio.wasm"
bundle() {
    wasm-bindgen --target web --no-typescript --out-dir "$1" --out-name studio "$artifact"
}
mkdir -p dist/classic
cp public/index.html public/style.css public/mark.svg dist/classic/
cp -R public/fonts dist/classic/
cp public/mark.svg src/studio/fonts/OFL.txt src/studio/LICENSE-LUCIDE dist/
cp public/gpui.html dist/index.html
if [ "${1:-}" != "--gpui-only" ]; then
    cargo build --locked --lib --release --no-default-features --target wasm32-unknown-unknown
    bundle dist/classic
fi
cargo rustc --locked --features gpui --release --lib --target wasm32-unknown-unknown -- -C link-arg=-zstack-size=8388608
bundle dist
