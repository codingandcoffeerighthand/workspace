use opentelemetry::{global, KeyValue};
use opentelemetry_otlp::WithExportConfig;
use opentelemetry_sdk::{
    propagation::TraceContextPropagator,
    resource::Resource,
    runtime::Tokio,
    trace::{self as sdktrace, BatchConfig},
};
use opentelemetry_semantic_conventions::resource;
use tracing_opentelemetry::OpenTelemetryLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

/// Dropped when the server shuts down — flushes all OTel pipelines.
pub struct TelemetryGuard;

impl Drop for TelemetryGuard {
    fn drop(&mut self) {
        global::shutdown_tracer_provider();
        tracing::info!("OpenTelemetry tracer shut down");
    }
}

/// Initialise tracing-subscriber with:
///   - JSON formatter (stdout)
///   - OpenTelemetry OTLP exporter (gRPC / tonic)
///   - EnvFilter driven by RUST_LOG / log_level param
pub fn init(
    service_name: &str,
    otlp_endpoint: &str,
    log_level: &str,
) -> anyhow::Result<TelemetryGuard> {
    // Propagate W3C TraceContext headers
    global::set_text_map_propagator(TraceContextPropagator::new());

    let resource = Resource::new(vec![
        KeyValue::new(resource::SERVICE_NAME, service_name.to_owned()),
        KeyValue::new(resource::SERVICE_VERSION, env!("CARGO_PKG_VERSION")),
    ]);

    let tracer = opentelemetry_otlp::new_pipeline()
        .tracing()
        .with_exporter(
            opentelemetry_otlp::new_exporter()
                .tonic()
                .with_endpoint(otlp_endpoint),
        )
        .with_trace_config(
            sdktrace::config()
                .with_resource(resource)
                .with_sampler(sdktrace::Sampler::AlwaysOn),
        )
        .with_batch_config(BatchConfig::default())
        .install_batch(Tokio)?;

    let otel_layer = OpenTelemetryLayer::new(tracer);

    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new(log_level));

    tracing_subscriber::registry()
        .with(filter)
        .with(tracing_subscriber::fmt::layer().json())
        .with(otel_layer)
        .init();

    Ok(TelemetryGuard)
}
