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

# Signs the exe with the release key (Ed25519). Installed copies of pulse only
# update to an exe whose signature matches the public key built into them, so a
# release without a signature must never go out.
: "${PULSE_SIGNING_KEY:?PULSE_SIGNING_KEY is not set; refusing to publish an unsigned pulse.exe}"
key="$(mktemp)"
trap 'rm -f "$key"' EXIT
printf '%s\n' "$PULSE_SIGNING_KEY" > "$key"
openssl pkeyutl -sign -inkey "$key" -rawin -in dist/pulse.exe -out dist/pulse.exe.sig
openssl pkey -in "$key" -pubout -out dist/public.pem
openssl pkeyutl -verify -pubin -inkey dist/public.pem -rawin -in dist/pulse.exe -sigfile dist/pulse.exe.sig
rm -f dist/public.pem
echo "built and signed dist/pulse.exe ${version}"
