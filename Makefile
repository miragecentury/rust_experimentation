# OCI image via Cloud Native Buildpacks (pack) + Paketo stack + Paketo community Rust buildpack
# Use buildpackless-base (multi-arch). builder-jammy-base is amd64-only; on Apple Silicon Docker
# would run the build under QEMU and rustc often segfaults — set PACK_PLATFORM=linux/arm64 (default
# below on arm64 hosts) or see README.
IMAGE_NAME ?= rust-experimentation:local
BUILDER ?= paketobuildpacks/builder-jammy-buildpackless-base
RUST_BUILDPACK ?= docker.io/paketocommunity/rust
UNAME_M := $(shell uname -m 2>/dev/null)
# Native arm64 Linux container on M* / arm64 Linux; leave empty on x86_64 (native amd64)
PACK_PLATFORM ?= $(if $(filter arm64 aarch64,$(UNAME_M)),linux/arm64,)

.PHONY: build-image
build-image:
	pack build "$(IMAGE_NAME)" \
		$(if $(PACK_PLATFORM),--platform $(PACK_PLATFORM),) \
		--path . \
		--builder "$(BUILDER)" \
		-b "$(RUST_BUILDPACK)" \
		--trust-extra-buildpacks
