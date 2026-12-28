// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.
//
// TelemetryConfig[#TODO] (shoule add some comments )
const DEFAULT_ENV: &str = "dev";
const DEFAULT_SERVICE_NAME: &str = "btcm-agent";
const DEFAULT_EXPORTER_ENDPOINT: &str = "";

pub struct TelemetryConfig {
    pub environment: String,
    pub otel_service_name: String,
    pub otel_exporter_endpoint: String,
}

impl Default for TelemetryConfig {
    fn default() -> Self {
        Self {
            environment: DEFAULT_ENV.into(),
            otel_service_name: DEFAULT_SERVICE_NAME.into(),
            otel_exporter_endpoint: DEFAULT_EXPORTER_ENDPOINT.into(),
        }
    }
}
