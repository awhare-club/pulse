#!/usr/bin/env bash
# Builds pulse.exe stamped with the release version. Run by semantic-release
# (prepareCmd) with the next version; the stamp is not committed, the tag is the
# source of truth. Usage: bash scripts/build-release.sh 1.2.3
set -euo pipefail

version="${1:?usage: build-release.sh <version>}"

# Cargo.toml's own version line (the first one), so the exe's file properties
# and window match the tag.
sed -i "0,/^version = \".*\"/s//version = \"${version}\"/" Cargo.toml
cargo build --release

mkdir -p dist
cp target/release/pulse.exe dist/pulse.exe
echo "built dist/pulse.exe ${version}"
