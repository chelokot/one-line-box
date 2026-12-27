#!/bin/sh
# Builds the program into build/. The core comes from an ordinary compiler unless `core/prove.sh` has already put the proved one there.
set -e
cd "$(dirname "$0")"
mkdir -p build
if [ ! -e build/proof/one-line-core ]; then
  (cd core && cargo build --release)
  cp core/target/release/one-line-core build/
fi
blood build --release app.main -o build/one-line-box
