set shell := ["bash", "-euc"]

# Show the available recipes
default:
    @just --list

# Run the unit tests (native)
test:
    cargo test

# Lint everything, including tests
lint:
    cargo clippy --all-targets

# Compile the crate to WebAssembly
wasm:
    cargo build --release --target wasm32-unknown-unknown

# Assemble the static site in dist/: index page, wasm and loader
site: wasm
    rm -rf dist
    mkdir -p dist
    cp index.html vendor/mq_js_bundle.js target/wasm32-unknown-unknown/release/homepage.wasm dist/

# Build the site and serve it at http://127.0.0.1:3000 (Ctrl+C to stop)
serve: site
    python3 -m http.server 3000 --bind 0.0.0.0 --directory dist

# Delete the built site
clean:
    rm -rf dist
    cargo clean
