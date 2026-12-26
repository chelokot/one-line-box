#!/bin/sh
set -e
cd "$(dirname "$0")/.."
web/build.sh
pages=$(mktemp -d)
git worktree add -q "$pages/site" gh-pages
cp web/index.html web/box.wasm "$pages/site/"
git -C "$pages/site" commit -qam "Publish $(git rev-parse --short HEAD)

Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>"
git -C "$pages/site" push -q origin gh-pages
git worktree remove "$pages/site"
rmdir "$pages"
