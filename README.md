# rust_experimentation

Minimal [Axum](https://github.com/tokio-rs/axum) HTTP service with [Tower](https://github.com/tower-rs/tower) middleware: `tower-http` request tracing, [OpenTelemetry](https://opentelemetry.io/) traces via OTLP/HTTP, and W3C `traceparent` handling through [axum-tracing-opentelemetry](https://crates.io/crates/axum-tracing-opentelemetry).

## Run locally

```sh
cargo run
```

- Listens on `0.0.0.0` and port **`8080`** by default, or the value of **`PORT`**.
- Routes: `GET /` and `GET /health` return **200** (liveness).

### Logging and tracing

| Environment variable | Role |
| --- | --- |
| `RUST_LOG` | [tracing-subscriber](https://docs.rs/tracing-subscriber) filter (e.g. `RUST_LOG=info` or `RUST_LOG=debug,tower_http=info`). If unset, defaults to `info` for the app and `tower_http` / `axum_tracing_opentelemetry`. |
| `OTEL_SERVICE_NAME` | OpenTelemetry `service.name` on the resource. Default: `rust_experimentation`. The SDK may also read standard `OTEL_RESOURCE_ATTRIBUTES` and related env vars. |
| `OTEL_EXPORTER_OTLP_ENDPOINT` | OTLP base URL for traces (e.g. `http://localhost:4318` for the collector HTTP port). The Rust OTLP HTTP exporter uses the standard [OTLP/HTTP](https://opentelemetry.io/docs/specs/otlp/) settings from the environment. |
| `OTEL_EXPORTER_OTLP_TRACES_ENDPOINT` | Traces-only endpoint, if you need a different URL than the generic `OTEL_EXPORTER_OTLP_ENDPOINT`. |

Traces are exported with the batch processor; on **Ctrl+C**, the process shuts down the HTTP server and then calls the tracer provider **`shutdown()`** to flush.

## Container image (Buildpacks + Paketo)

The image is built with the **pack** CLI, a **Paketo** base [builder](https://paketo.io/docs/concepts/builders/) (stacks and lifecycle), and the **Paketo community** [Rust](https://github.com/paketo-community/rust) meta-buildpack (not included in the default full builder, so you pass it explicitly).

**Prerequisites:** [Docker](https://docs.docker.com/get-docker/) and [pack](https://buildpacks.io/docs/app-developer-guide/install-pack/).

**Build** (from the repository root):

```sh
pack build rust-experimentation:local \
  --path . \
  --builder paketobuildpacks/builder-jammy-base \
  -b docker.io/paketocommunity/rust \
  --trust-extra-buildpacks
```

Or use **`make build-image`** / **`./scripts/build-image.sh`** (same command; overridable `IMAGE_NAME`, `BUILDER`, `RUST_BUILDPACK`).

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
