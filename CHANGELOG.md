# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project follows [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Added a layered Rust backend structure with room and user APIs, WebSocket chat support, domain/usecase/repository modules, and integration tests.
- Added JWT-based session handling via `access_token` cookie for user creation and WebSocket authentication.
- Added an Angular web application with REST/WebSocket service clients for interacting with backend room and user flows.
- Added local orchestration and build assets including `docker-compose.yaml`, `project.toml`, and npm workspace metadata.

### Changed
- Updated backend dependencies and lockfile to support WebSocket flows, persistence, authentication, and test infrastructure.
- Updated build and container tooling (`Makefile`, `scripts/build-image.sh`) and documentation (`README.md`) for the new full-stack workflow.
