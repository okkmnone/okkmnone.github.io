set shell := ["bash", "-euc"]

_default:
    @just --list

test:
    cargo test

lint:
    cargo clippy --all-targets

wasm:
    cargo build --release --target wasm32-unknown-unknown

dist: wasm
    rm -rf dist
    mkdir -p dist
    cp index.html vendor/mq_js_bundle.js target/wasm32-unknown-unknown/release/homepage.wasm dist/

serve: dist
    python3 -m http.server 3000 --bind 0.0.0.0 --directory dist

clean:
    rm -rf dist
    cargo clean
