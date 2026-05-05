use config::{Config, Environment, File};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub server:    ServerConfig,
    pub database:  DatabaseConfig,
    pub redis:     RedisConfig,
    pub nats:      NatsConfig,
    pub telemetry: TelemetryConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    pub url:             String,
    pub max_connections: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RedisConfig {
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NatsConfig {
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetryConfig {
    pub otlp_endpoint: String,
    pub service_name:  String,
    pub log_level:     String,
}

impl AppConfig {
    /// Load from config/default.toml → config/local.toml → ENV vars.
    /// ENV vars use __ as separator, e.g. SERVER__PORT=9000
    pub fn load() -> anyhow::Result<Self> {
        let cfg = Config::builder()
            .add_source(File::with_name("config/default").required(false))
            .add_source(File::with_name("config/local").required(false))
            .add_source(Environment::default().separator("__"))
            .build()?;
        Ok(cfg.try_deserialize()?)
    }
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            server: ServerConfig {
                host: "0.0.0.0".into(),
                port: 8080,
            },
            database: DatabaseConfig {
                url: "postgres://postgres:password@localhost:5432/app".into(),
                max_connections: 10,
            },
            redis: RedisConfig {
                url: "redis://localhost:6379".into(),
            },
            nats: NatsConfig {
                url: "nats://localhost:4222".into(),
            },
            telemetry: TelemetryConfig {
                otlp_endpoint: "http://localhost:4317".into(),
                service_name:  "my-service".into(),
                log_level:     "info".into(),
            },
        }
    }
}
