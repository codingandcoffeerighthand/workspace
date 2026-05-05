use std::sync::Arc;
use actix_web::{middleware as actix_mw, web, App, HttpServer};
use tokio::sync::Mutex;
use tracing::info;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // ── 1. Configuration ──────────────────────────────────────────
    let cfg = app_config::AppConfig::load().unwrap_or_default();

    // ── 2. Telemetry (tracing + OTel OTLP) ───────────────────────
    let _otel_guard = telemetry::init(
        &cfg.telemetry.service_name,
        &cfg.telemetry.otlp_endpoint,
        &cfg.telemetry.log_level,
    )?;

    info!(
        host = %cfg.server.host,
        port = cfg.server.port,
        "Starting server"
    );

    // ── 3. Database pool ──────────────────────────────────────────
    let pool = db::create_pool(&cfg.database.url, cfg.database.max_connections).await?;

    // ── 4. Infrastructure wiring ──────────────────────────────────
    let user_repo: Arc<dyn domain::repository::user_repository::UserRepository> =
        Arc::new(db::PgUserRepository::new(pool.clone()));

    let user_service  = Arc::new(application::service::user_service::UserService::new(user_repo));
    let cache         = Arc::new(Mutex::new(app_cache::CacheClient::new(&cfg.redis.url).await?));
    let nats          = Arc::new(messaging::NatsClient::connect(&cfg.nats.url).await?);

    // ── 5. Example NATS subscription ─────────────────────────────
    nats.subscribe("events.user.created", |msg| async move {
        info!(subject = %msg.subject, "NATS event received");
    })
    .await?;

    // ── 6. App state ──────────────────────────────────────────────
    let state = api::app_state::AppState {
        user_service,
        cache,
        nats,
    };

    // ── 7. HTTP server ────────────────────────────────────────────
    let bind = format!("{}:{}", cfg.server.host, cfg.server.port);

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(state.clone()))
            // Middleware (outermost first)
            .wrap(api::middleware::tracing_mw::TracingMiddleware)
            .wrap(actix_mw::Compress::default())
            // Routes
            .configure(api::route::configure)
            .route("/ws", web::get().to(ws::handler::ws_handler))
    })
    .bind(&bind)?
    .run()
    .await?;

    Ok(())
}
