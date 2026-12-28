// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use std::time::Duration;

use opentelemetry::{KeyValue, global};
use opentelemetry_appender_tracing::layer::OpenTelemetryTracingBridge;
use opentelemetry_otlp::WithExportConfig;
use opentelemetry_sdk::Resource;
use opentelemetry_sdk::logs::SdkLoggerProvider;
use opentelemetry_sdk::metrics::{PeriodicReader, SdkMeterProvider};
use opentelemetry_sdk::trace::SdkTracerProvider;
use tracing_opentelemetry::OpenTelemetryLayer;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{EnvFilter, Layer};

use crate::version::AGENT_VERSION;

use super::config::TelemetryConfig;
use super::error::TelemetryError;

pub struct TelemetryGuard {
    trace_provider: SdkTracerProvider,
    logger_provider: SdkLoggerProvider,
    meter_provider: SdkMeterProvider,
}

impl TelemetryGuard {
    pub fn init(config: TelemetryConfig) -> Result<Self, TelemetryError> {
        let resource = Resource::builder()
            .with_service_name(config.otel_service_name.clone())
            .with_attribute(KeyValue::new("agent.version", AGENT_VERSION))
            .build();

        // tracer 初始化
        let trace_exporter = opentelemetry_otlp::SpanExporter::builder()
            .with_tonic()
            .with_endpoint(&config.otel_exporter_endpoint)
            .with_timeout(Duration::from_secs(10))
            .build()?;

        let trace_provider = SdkTracerProvider::builder()
            .with_batch_exporter(trace_exporter)
            .with_resource(resource.clone())
            .build();

        global::set_tracer_provider(trace_provider.clone());

        // 设置metrics
        let metrics_exporter = opentelemetry_otlp::MetricExporter::builder()
            .with_tonic()
            .with_endpoint(&config.otel_exporter_endpoint)
            .with_timeout(10 * Duration::from_secs(10))
            .build()?;

        let metrics_reader = PeriodicReader::builder(metrics_exporter)
            .with_interval(Duration::from_secs(10))
            .build();

        let meter_provider = SdkMeterProvider::builder()
            .with_reader(metrics_reader)
            .with_resource(resource.clone())
            .build();

        global::set_meter_provider(meter_provider.clone());

        // 设置logger
        let logger_exporter = opentelemetry_otlp::LogExporter::builder()
            .with_tonic()
            .with_endpoint(&config.otel_exporter_endpoint)
            .with_timeout(Duration::from_secs(10))
            .build()?;

        let logger_provider = SdkLoggerProvider::builder()
            .with_batch_exporter(logger_exporter)
            .with_resource(resource.clone())
            .build();

        let otel_log_layer = OpenTelemetryTracingBridge::new(&logger_provider);
        let tracer = global::tracer(config.otel_service_name.clone());

        let telemetry_layer = OpenTelemetryLayer::new(tracer);

        let env_filter =
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

        let fmt_layzer = if config.environment == "prod" {
            tracing_subscriber::fmt::layer().json().boxed()
        } else {
            tracing_subscriber::fmt::layer().pretty().boxed()
        };

        tracing_subscriber::registry()
            .with(env_filter)
            .with(telemetry_layer)
            .with(otel_log_layer)
            .with(fmt_layzer)
            .init();

        tracing::info!(
            service = %config.otel_service_name,
            endpoint = %config.otel_exporter_endpoint,
            "Telemetry initialized with OTLP trace, metric, and log export"
        );

        Ok(TelemetryGuard {
            trace_provider,
            logger_provider,
            meter_provider,
        })
    }

    pub fn shutdown(&self) {
        if let Err(e) = self.trace_provider.shutdown() {
            eprintln!("Error shutting tracer_provider : {e}");
        }

        if let Err(e) = self.logger_provider.shutdown() {
            eprintln!("Error shutting tracer_provider : {e}");
        }

        if let Err(e) = self.meter_provider.shutdown() {
            eprintln!("Error shutting tracer_provider : {e}");
        }
    }
}
