#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --release --locked
version=$(awk -F '"' '/^version *=/ {print $2; exit}' Cargo.toml)
out="target/cybermod-v$version-steamdeck"
mkdir -p "$out"
install -m 755 target/release/cybermod scripts/install.sh "$out/"
install -m 644 README.md "$out/"
(cd "$out" && sha256sum cybermod > SHA256SUMS)
tar -C "$out" -czf "$out.tar.gz" cybermod README.md install.sh SHA256SUMS
echo "$out.tar.gz"
