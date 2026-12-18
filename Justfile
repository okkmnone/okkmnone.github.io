set shell := ["bash", "-euc"]

_default:
    @just --list

clean:
    rm -fr dist
    cargo clean

dist: wasm
    rm -fr ./dist
    mkdir -p ./dist
    cp -fv index.html vendor/mq_js_bundle.js target/wasm32-unknown-unknown/release/homepage.wasm ./dist

fmt:
    cargo fmt

lint:
    cargo clippy --all-targets

serve: dist
    python3 -m http.server 3000 --bind 0.0.0.0 --directory dist

test:
    cargo test

wasm: fmt
    cargo build --release --target wasm32-unknown-unknown
