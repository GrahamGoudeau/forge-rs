#!/bin/bash
# Build the site into web/site: the decks and card scripts it embeds (prep), card images (Scryfall), and the engine as WebAssembly.
set -e; cd "$(dirname "$0")"; export PATH=$HOME/.cargo/bin:$PATH
cargo build -q --profile prep --bin prep && ./target/prep/prep ../oracle/decks decks
[ -f site/cards.json ] && [ "${IMAGES:-}" != 1 ] || python3 images.py
cargo build -q --release --lib --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/forge_web.wasm site/forge.wasm
ls -la site
