#!/bin/sh
# Puts everything the page needs into build/web.
set -e
cd "$(dirname "$0")/../core"
site=../build/web
mkdir -p $site
cargo build --release --lib --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/one_line_web.wasm $site/core.wasm
export BLOOD_WASM_LD="$(rustc --print sysroot)/lib/rustlib/$(rustc --print host-tuple)/bin/gcc-ld/wasm-ld"
cd ..
blood build --release web --target wasm32-unknown-unknown --emit cdylib -o build/web/page.wasm
cp web/index.html web/page.js web/card.png build/web/
