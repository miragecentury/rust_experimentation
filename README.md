# rust_experimentation

Minimal [Axum](https://github.com/tokio-rs/axum) HTTP service with [Tower](https://github.com/tower-rs/tower) middleware: `tower-http` request tracing, [OpenTelemetry](https://opentelemetry.io/) traces via OTLP/HTTP, and W3C `traceparent` handling through [axum-tracing-opentelemetry](https://crates.io/crates/axum-tracing-opentelemetry).

## Run locally

```sh
cd web && npm ci && npm run build
cd ..
cargo run
```

- Listens on `0.0.0.0` and port **`8080`** by default, or the value of **`PORT`**.
- Routes:
  - `GET /` serves the Angular app from `web/dist/web/browser`.
  - `GET /api/health` returns **200** (liveness).
  - Rooms REST API under `/api/rooms`.
  - Users REST API under `/api/users`. **`POST /api/users`** creates a user and responds with **`Set-Cookie`**: HttpOnly JWT in cookie **`access_token`** (same origin as the app).
  - WebSocket endpoint at **`/api/ws`**. On upgrade, the server validates the JWT from the **`access_token`** cookie first; **`Authorization: Bearer <token>`** and **`?token=<jwt>`** remain supported for tools and tests.

### JWT and session cookie

| Environment variable | Role |
| --- | --- |
| `JWT_SECRET` | HMAC key for signing and verifying JWTs. Default in dev: `dev-secret`. |
| `JWT_ISSUER` / `JWT_AUDIENCE` | Optional `iss` / `aud` claims; validator rejects mismatch when set. |
| `JWT_TTL_SECS` | Token lifetime in seconds for newly issued cookies. Default: **86400** (24h). |
| `JWT_COOKIE_SECURE` | If `true` or `1`, `Set-Cookie` includes **`Secure`** (use with HTTPS). Default: **false** (local HTTP). |

### Logging and tracing

| Environment variable | Role |
| --- | --- |
| `RUST_LOG` | [tracing-subscriber](https://docs.rs/tracing-subscriber) filter (e.g. `RUST_LOG=info` or `RUST_LOG=debug,tower_http=info`). If unset, defaults to `info` for the app and `tower_http` / `axum_tracing_opentelemetry`. |
| `OTEL_SERVICE_NAME` | OpenTelemetry `service.name` on the resource. Default: `rust_experimentation`. The SDK may also read standard `OTEL_RESOURCE_ATTRIBUTES` and related env vars. |
| `OTEL_EXPORTER_OTLP_ENDPOINT` | OTLP base URL for traces (e.g. `http://localhost:4318` for the collector HTTP port). The Rust OTLP HTTP exporter uses the standard [OTLP/HTTP](https://opentelemetry.io/docs/specs/otlp/) settings from the environment. |
| `OTEL_EXPORTER_OTLP_TRACES_ENDPOINT` | Traces-only endpoint, if you need a different URL than the generic `OTEL_EXPORTER_OTLP_ENDPOINT`. |

Traces are exported with the batch processor; on **Ctrl+C**, the process shuts down the HTTP server and then calls the tracer provider **`shutdown()`** to flush.

## Container image (Buildpacks + Paketo)

The image is built with the **pack** CLI, a **Paketo** [Jammy](https://github.com/paketo-buildpacks/jammy-base-stack) run/build stack, and a `project.toml` descriptor that runs **Paketo Node.js** (to build `web/dist`) before **Paketo community Rust** (to build the Axum binary). This repo uses the **buildpackless** [base builder](https://github.com/paketo-buildpacks/builder-jammy-buildpackless-base) so only the stack + lifecycle is baked in, while buildpacks are declared by descriptor. That image is **multi-arch** (amd64 and arm64). The older `builder-jammy-base` is effectively **linux/amd64** only, which on **Apple Silicon** often forces QEMU emulation and can make **`rustc` segfault** during the build; see below.

**Prerequisites:** [Docker](https://docs.docker.com/get-docker/) and [pack](https://buildpacks.io/docs/app-developer-guide/install-pack/).

**Build** (from the repository root):

```sh
pack build rust-experimentation:local \
  --path . \
  --platform linux/arm64 \
  --builder paketobuildpacks/builder-jammy-buildpackless-base \
  --descriptor project.toml \
  --trust-extra-buildpacks
```

On **x86_64** Linux (and Intel Macs), you can **omit** `--platform` (or use `linux/amd64`).

Or use **`make build-image`** / **`./scripts/build-image.sh`**: on **arm64** hosts, `make` adds `--platform linux/arm64` automatically. Override with e.g. `make build-image PACK_PLATFORM=linux/amd64` if you need an amd64 image (slower and sometimes unstable under emulation on M-series Macs).

With the descriptor-based flow, raw `pack build` and `make build-image` both build `/web` assets during CNB build and keep `web/dist` in the runtime image.

**Environment:** `IMAGE_NAME`, `BUILDER`, `PROJECT_DESCRIPTOR` (default `project.toml`), optional `PACK_PLATFORM`, optional `WEB_DIR` (for manual `make build-web` only).

**Static assets smoke check** (after image build):

```sh
docker run --rm --entrypoint /bin/sh rust-experimentation:local -lc \
  'test -f /workspace/web/dist/web/browser/index.html && echo "web assets present"'
```

**Run** (map the app port and set telemetry if needed):

```sh
docker run --rm -p 8080:8080 \
  -e PORT=8080 \
  -e OTEL_EXPORTER_OTLP_ENDPOINT=http://host.docker.internal:4318 \
  -e OTEL_SERVICE_NAME=rust_experimentation \
  rust-experimentation:local
```

Adjust `OTEL_EXPORTER_OTLP_*` to point at your OpenTelemetry Collector or compatible backend.

## License

See [LICENSE](LICENSE).
