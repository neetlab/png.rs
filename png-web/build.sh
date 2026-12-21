set -eou pipefail

cargo build --target wasm32-unknown-unknown --release
wasm-bindgen --target web --out-dir ./dist ../target/wasm32-unknown-unknown/release/png_web.wasm
