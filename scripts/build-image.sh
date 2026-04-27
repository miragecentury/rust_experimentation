#!/usr/bin/env sh
set -eu
cd "$(dirname "$0")/.."
IMAGE_NAME="${IMAGE_NAME:-rust-experimentation:local}"
BUILDER="${BUILDER:-paketobuildpacks/builder-jammy-base}"
RUST_BUILDPACK="${RUST_BUILDPACK:-docker.io/paketocommunity/rust}"

pack build "$IMAGE_NAME" \
	--path . \
	--builder "$BUILDER" \
	-b "$RUST_BUILDPACK" \
	--trust-extra-buildpacks
