# OCI image via Cloud Native Buildpacks (pack) + Paketo base builder + Paketo community Rust buildpack
IMAGE_NAME ?= rust-experimentation:local
BUILDER ?= paketobuildpacks/builder-jammy-base
RUST_BUILDPACK ?= docker.io/paketocommunity/rust

.PHONY: build-image
build-image:
	pack build "$(IMAGE_NAME)" \
		--path . \
		--builder "$(BUILDER)" \
		-b "$(RUST_BUILDPACK)" \
		--trust-extra-buildpacks
