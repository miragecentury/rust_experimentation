# OCI image via Cloud Native Buildpacks (pack) + descriptor-defined Node.js + Rust buildpacks
# Use buildpackless-base (multi-arch). builder-jammy-base is amd64-only; on Apple Silicon Docker
# would run the build under QEMU and rustc often segfaults — set PACK_PLATFORM=linux/arm64 (default
# below on arm64 hosts) or see README.
IMAGE_NAME ?= rust-experimentation:local
BUILDER ?= paketobuildpacks/builder-jammy-buildpackless-base
PROJECT_DESCRIPTOR ?= project.toml
WEB_DIR ?= web
UNAME_M := $(shell uname -m 2>/dev/null)
# Native arm64 Linux container on M* / arm64 Linux; leave empty on x86_64 (native amd64)
PACK_PLATFORM ?= $(if $(filter arm64 aarch64,$(UNAME_M)),linux/arm64,)

.PHONY: build-web build-image
build-web:
	cd "$(WEB_DIR)" && npm ci && npm run build

build-image:
	pack build "$(IMAGE_NAME)" \
		$(if $(PACK_PLATFORM),--platform $(PACK_PLATFORM),) \
		--path . \
		--builder "$(BUILDER)" \
		--descriptor "$(PROJECT_DESCRIPTOR)" \
		--trust-extra-buildpacks
