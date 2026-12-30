// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.
//
const DEFAULT_ENV: &str = "dev";
const DEFAULT_SERVICE_NAME: &str = "btcm-agent";

pub struct TelemetryConfig {
    pub environment: String,
    pub otel_service_name: String,
    pub otel_exporter_endpoint: Option<String>,
    pub otel_exporter_metrics_endpoint: Option<String>,
    pub otel_exporter_logs_endpoint: Option<String>,
    pub public_key: Option<String>,
    pub secret_key: Option<String>,
}

impl Default for TelemetryConfig {
    fn default() -> Self {
        let otel_exporter_endpoint = std::env::var("OTEL_EXPORTER_ENDPOINT").ok();
        let otel_exporter_metrics_endpoint = std::env::var("OTEL_EXPORTER_ENDPOINT").ok();
        let otel_exporter_logs_endpoint = std::env::var("OTEL_EXPORTER_LOGS_ENDPOINT").ok();
        Self {
            environment: DEFAULT_ENV.into(),
            otel_service_name: DEFAULT_SERVICE_NAME.into(),
            otel_exporter_endpoint,
            otel_exporter_metrics_endpoint,
            otel_exporter_logs_endpoint,
            public_key: std::env::var("OTEL_PUBLIC_KEY").ok(),
            secret_key: std::env::var("OTEL_SECRET_KEY").ok(),
        }
    }
}
