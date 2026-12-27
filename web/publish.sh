#!/bin/sh
set -e
cd "$(dirname "$0")/.."
web/build.sh
node web/same.mjs 240
pages=$(mktemp -d)
git worktree add -q "$pages/site" gh-pages
git -C "$pages/site" rm -q --ignore-unmatch box.wasm
cp build/web/* "$pages/site/"
git -C "$pages/site" add .
git -C "$pages/site" commit -qm "Publish $(git rev-parse --short HEAD)

Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>"
git -C "$pages/site" push -q origin gh-pages
git worktree remove "$pages/site"
rmdir "$pages"
