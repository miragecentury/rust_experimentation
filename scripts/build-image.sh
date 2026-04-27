#!/usr/bin/env sh
set -eu
cd "$(dirname "$0")/.."
# Delegate to Makefile so pack flags (builder, --platform on arm64) stay in one place.
: "${IMAGE_NAME:=rust-experimentation:local}"
: "${BUILDER:=paketobuildpacks/builder-jammy-buildpackless-base}"
: "${RUST_BUILDPACK:=docker.io/paketocommunity/rust}"
# Optional: PACK_PLATFORM=linux/amd64 to force x86_64 (e.g. match prod; may be slow / fragile on Apple Silicon)
export IMAGE_NAME BUILDER RUST_BUILDPACK
if [ -n "${PACK_PLATFORM+x}" ]; then
	export PACK_PLATFORM
fi
exec make build-image
