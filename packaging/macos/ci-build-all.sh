#!/usr/bin/env bash
set -euo pipefail

if [[ $# -lt 1 || $# -gt 2 ]]; then
  echo "Usage: $0 <version> [out_dir]" >&2
  exit 1
fi

VERSION="${1#v}"
OUT_DIR="${2:-dist}"

cargo build --locked --release -p chercio --target aarch64-apple-darwin
bash packaging/macos/package.sh "${VERSION}" "arm64" "target/aarch64-apple-darwin/release/chercio" "${OUT_DIR}"

cargo build --locked --release -p chercio --target x86_64-apple-darwin
bash packaging/macos/package.sh "${VERSION}" "x64" "target/x86_64-apple-darwin/release/chercio" "${OUT_DIR}"
