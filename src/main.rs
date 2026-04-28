use axum::http::StatusCode;
use axum::routing::get;
use axum::Router;
use axum_tracing_opentelemetry::middleware::{OtelAxumLayer, OtelInResponseLayer};
use mongodb::Client;
use opentelemetry::global;
use opentelemetry::KeyValue;
use opentelemetry_sdk::propagation::TraceContextPropagator;
use opentelemetry_sdk::trace::SdkTracerProvider;
use opentelemetry_sdk::Resource;
use opentelemetry_semantic_conventions::resource::SERVICE_NAME;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::signal;
use tower::ServiceBuilder;
use tower_http::normalize_path::NormalizePathLayer;
use tower_http::services::{ServeDir, ServeFile};
use tower_http::trace::TraceLayer;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::EnvFilter;

use rust_experimentation::api;
use rust_experimentation::domain::presence::NoopUserPresencePort;
use rust_experimentation::api::rooms::route::RoomsApiState;
use rust_experimentation::api::users::route::UsersApiState;
use rust_experimentation::api::ws::route::WsApiState;
use rust_experimentation::infrastructure::valkey::{start_room_event_listener_with_handler, ValkeyRoomEventPublisher};
use rust_experimentation::infrastructure::ws_hub::WsHub;
use rust_experimentation::repositories::room_events::MongoRoomEventRepository;
use rust_experimentation::repositories::room_memberships::MongoRoomMembershipRepository;
use rust_experimentation::repositories::rooms::MongoRoomRepository;
use rust_experimentation::repositories::users::MongoUserRepository;
use rust_experimentation::security::jwt::{JwtIssuer, JwtValidator};
use rust_experimentation::usecases::rooms::{
    CreateRoomUseCaseBuilder, DeleteRoomUseCaseBuilder, SearchRoomsUseCaseBuilder,
    JoinRoomUseCaseBuilder, PostRoomMessageUseCaseBuilder, UpdateRoomUseCaseBuilder,
};
use rust_experimentation::usecases::users::{
    CreateUserUseCaseBuilder, DeleteUserUseCaseBuilder, SearchUsersUseCaseBuilder,
    UpdateUserUseCaseBuilder,
};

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

fn app(rooms_state: RoomsApiState, users_state: UsersApiState, ws_state: WsApiState) -> Router {
    let web_assets = ServeDir::new("web/dist/web/browser")
        .fallback(ServeFile::new("web/dist/web/browser/index.html"));

    Router::new()
        .nest(
            api::paths::API_PREFIX,
            Router::new()
                .route(api::paths::API_HEALTH_PATH, get(health))
                .nest(api::paths::API_ROOMS_PATH, api::rooms::route::routes(rooms_state))
                .nest(api::paths::API_USERS_PATH, api::users::route::routes(users_state))
                .nest(api::paths::API_WS_PATH, api::ws::route::routes(ws_state)),
        )
        .fallback_service(web_assets)
        .layer(NormalizePathLayer::trim_trailing_slash())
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

    let mongo_url =
        std::env::var("MONGO_URL").unwrap_or_else(|_| "mongodb://localhost:27017".to_string());
    let mongo_db =
        std::env::var("MONGO_DB_NAME").unwrap_or_else(|_| "rust_experimentation".to_string());
    let valkey_url =
        std::env::var("VALKEY_URL").unwrap_or_else(|_| "redis://localhost:6379".to_string());
    let jwt_secret = std::env::var("JWT_SECRET").unwrap_or_else(|_| "dev-secret".to_string());
    let jwt_issuer = std::env::var("JWT_ISSUER").ok();
    let jwt_audience = std::env::var("JWT_AUDIENCE").ok();
    let jwt_ttl_secs: u64 = std::env::var("JWT_TTL_SECS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(86_400);
    let jwt_cookie_secure = std::env::var("JWT_COOKIE_SECURE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    let jwt_issuer_signer = Arc::new(JwtIssuer::from_secret(
        &jwt_secret,
        jwt_issuer.as_deref(),
        jwt_audience.as_deref(),
        jwt_ttl_secs,
    ));
    let mongo_client = Client::with_uri_str(&mongo_url).await?;
    let database = mongo_client.database(&mongo_db);
    let room_repository = Arc::new(MongoRoomRepository::new(database.clone()));
    let room_membership_repository = Arc::new(MongoRoomMembershipRepository::new(database.clone()));
    let room_event_repository = Arc::new(MongoRoomEventRepository::new(database.clone()));
    let user_repository = Arc::new(MongoUserRepository::new(mongo_client.database(&mongo_db)));
    let valkey_client = redis::Client::open(valkey_url.as_str())?;
    let room_event_publisher = Arc::new(ValkeyRoomEventPublisher::new(valkey_client.clone()));
    let presence_port = Arc::new(NoopUserPresencePort);
    let ws_hub = WsHub::default();
    let ws_hub_for_listener = ws_hub.clone();

    let _room_event_listener = start_room_event_listener_with_handler(
        valkey_client,
        room_event_repository.clone(),
        Some(Arc::new(move |event| {
            let hub = ws_hub_for_listener.clone();
            tokio::spawn(async move {
                hub.publish_event(&event).await;
            });
        })),
    );
    let rooms_state = RoomsApiState {
        create_use_case_builder: CreateRoomUseCaseBuilder::new(room_repository.clone()),
        update_use_case_builder: UpdateRoomUseCaseBuilder::new(room_repository.clone()),
        search_use_case_builder: SearchRoomsUseCaseBuilder::new(room_repository.clone()),
        delete_use_case_builder: DeleteRoomUseCaseBuilder::new(room_repository),
        join_use_case_builder: JoinRoomUseCaseBuilder::new(
            room_membership_repository.clone(),
            room_event_publisher.clone(),
            presence_port.clone(),
        ),
    };
    let users_state = UsersApiState {
        jwt_issuer: jwt_issuer_signer.clone(),
        jwt_cookie_secure,
        create_use_case_builder: CreateUserUseCaseBuilder::new(user_repository.clone()),
        update_use_case_builder: UpdateUserUseCaseBuilder::new(user_repository.clone()),
        search_use_case_builder: SearchUsersUseCaseBuilder::new(user_repository.clone()),
        delete_use_case_builder: DeleteUserUseCaseBuilder::new(user_repository),
    };
    let ws_state = WsApiState {
        jwt_validator: Arc::new(JwtValidator::from_secret(
            &jwt_secret,
            jwt_issuer.as_deref(),
            jwt_audience.as_deref(),
        )),
        ws_hub,
        join_use_case_builder: JoinRoomUseCaseBuilder::new(
            room_membership_repository,
            room_event_publisher.clone(),
            presence_port,
        ),
        post_message_use_case_builder: PostRoomMessageUseCaseBuilder::new(
            room_event_repository,
            room_event_publisher.clone(),
        ),
        event_publisher: room_event_publisher,
    };

    let addr = SocketAddr::from((std::net::Ipv4Addr::UNSPECIFIED, port));
    let listener = tokio::net::TcpListener::bind(addr).await?;

    tracing::info!(%addr, "listening");

    let app = app(rooms_state, users_state, ws_state);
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
