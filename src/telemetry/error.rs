// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use std::panic::Location;

use thiserror::Error;

type ErrorLocation = &'static Location<'static>;

#[derive(Debug, Error)]
pub enum TelemetryError {
    #[error("Telemetry 错误: {message}（at {location}）")]
    Other {
        message: String,
        location: ErrorLocation,
    },

    #[error("Otel exporter build error: {source}（at {location}）")]
    ExporterBuildError {
        source: opentelemetry_otlp::ExporterBuildError,
        location: ErrorLocation,
    },
}

impl TelemetryError {
    #[track_caller]
    pub fn other(message: impl Into<String>) -> Self {
        Self::Other {
            message: message.into(),
            location: Location::caller(),
        }
    }
}

impl From<opentelemetry_otlp::ExporterBuildError> for TelemetryError {
    #[track_caller]
    fn from(source: opentelemetry_otlp::ExporterBuildError) -> Self {
        Self::ExporterBuildError {
            source,
            location: Location::caller(),
        }
    }
}
