use axum::http::StatusCode;
use axum::routing::get;
use axum::Router;
use axum_tracing_opentelemetry::middleware::{OtelAxumLayer, OtelInResponseLayer};
use opentelemetry::global;
use opentelemetry::KeyValue;
use opentelemetry_sdk::propagation::TraceContextPropagator;
use opentelemetry_sdk::trace::SdkTracerProvider;
use opentelemetry_sdk::Resource;
use opentelemetry_semantic_conventions::resource::SERVICE_NAME;
use std::net::SocketAddr;
use tokio::signal;
use tower::ServiceBuilder;
use tower_http::trace::TraceLayer;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::EnvFilter;

const DEFAULT_SERVICE_NAME: &str = "rust_experimentation";
const DEFAULT_PORT: u16 = 8080;

fn set_global_text_map_propagator() {
    global::set_text_map_propagator(TraceContextPropagator::new());
}

fn init_tracer_provider(
    service_name: &str,
) -> Result<SdkTracerProvider, opentelemetry_otlp::ExporterBuildError> {
    let resource = Resource::builder()
        .with_attributes([KeyValue::new(
            SERVICE_NAME,
            opentelemetry::Value::from(service_name.to_string()),
        )])
        .build();

    let exporter = opentelemetry_otlp::SpanExporter::builder()
        .with_http()
        .build()?;

    let provider = SdkTracerProvider::builder()
        .with_resource(resource)
        .with_batch_exporter(exporter)
        .build();

    Ok(provider)
}

async fn health() -> StatusCode {
    StatusCode::OK
}

fn app() -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/", get(health))
        .layer(ServiceBuilder::new().layer(TraceLayer::new_for_http()))
        .layer(OtelInResponseLayer)
        .layer(OtelAxumLayer::default())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    set_global_text_map_propagator();

    let service_name =
        std::env::var("OTEL_SERVICE_NAME").unwrap_or_else(|_| DEFAULT_SERVICE_NAME.to_string());

    let provider = init_tracer_provider(&service_name)?;
    let provider_shutdown = provider.clone();
    global::set_tracer_provider(provider);

    let tracer = global::tracer("rust_experimentation");
    let otel_layer = tracing_opentelemetry::layer().with_tracer(tracer);

    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,tower_http=info,axum_tracing_opentelemetry=info"));

    tracing_subscriber::registry()
        .with(filter)
        .with(otel_layer)
        .with(tracing_subscriber::fmt::layer())
        .init();

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(DEFAULT_PORT);
    let addr = SocketAddr::from((std::net::Ipv4Addr::UNSPECIFIED, port));
    let listener = tokio::net::TcpListener::bind(addr).await?;

    tracing::info!(%addr, "listening");

    let app = app();
    let serve = axum::serve(listener, app);

    let graceful = async {
        signal::ctrl_c()
            .await
            .expect("failed to listen for shutdown signal");
        tracing::info!("shutdown signal received");
    };

    if let Err(e) = serve.with_graceful_shutdown(graceful).await {
        tracing::error!(error = %e, "server error");
    }

    if let Err(e) = provider_shutdown.shutdown() {
        tracing::error!(?e, "tracer provider shutdown");
    }

    Ok(())
}
