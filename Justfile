set shell := ["bash", "-euc"]

_default:
    @just --list

bootstrap:
    rustup component add rustfmt

clean:
    rm -fr dist
    cargo clean

dist: wasm
    rm -fr ./dist
    mkdir -p ./dist
    cp -fv index.html target/wasm32-unknown-unknown/release/homepage.wasm vendor/mq_js_bundle.js ./dist
    cp -r pages ./dist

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
