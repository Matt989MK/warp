#!/usr/bin/env bash
#
# One-shot build of WarpOss.app on a fresh/rented macOS box (Apple silicon).
# Assumes: macOS arm64, full Xcode installed, Homebrew installed, internet.
#
# Usage (after `git clone -b feat/conductor https://github.com/Matt989MK/warp.git && cd warp`):
#   bash scripts/cloud-build.sh
#
# Produces: ~/WarpOss.app.zip  — download it, unzip, drag WarpOss.app to /Applications.
set -euo pipefail

echo "==> protoc"
command -v protoc >/dev/null || brew install protobuf

echo "==> Metal toolchain (no-op if already present)"
xcodebuild -downloadComponent MetalToolchain || true

echo "==> Rust toolchain"
if ! command -v cargo >/dev/null; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
fi
# shellcheck disable=SC1091
source "$HOME/.cargo/env"
rustup show
rustup target add aarch64-apple-darwin

echo "==> cargo-bundle (fork that supports --profile)"
command -v cargo-bundle >/dev/null || \
  cargo install cargo-bundle --git https://github.com/burtonageo/cargo-bundle \
    --rev ae4c76e92c08774bf54ff077b1c52e3d1cd6c16d

echo "==> build + bundle WarpOss.app (no launch)"
WARP_SKIP_GCLOUD_AUTH=1 WARP_SKIP_COMMON_SKILLS_INSTALL=1 ./script/run --dont-open

echo "==> zip"
ditto -c -k --keepParent target/debug/bundle/osx/WarpOss.app "$HOME/WarpOss.app.zip"
echo "DONE -> $HOME/WarpOss.app.zip"
