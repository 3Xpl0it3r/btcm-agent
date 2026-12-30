// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use std::collections::HashMap;
use std::time::Duration;

use base64::Engine as _;
use opentelemetry::{KeyValue, global};
use opentelemetry_appender_tracing::layer::OpenTelemetryTracingBridge;
use opentelemetry_otlp::{WithExportConfig, WithHttpConfig};
use opentelemetry_sdk::Resource;
use opentelemetry_sdk::logs::SdkLoggerProvider;
use opentelemetry_sdk::metrics::{PeriodicReader, SdkMeterProvider};
use opentelemetry_sdk::testing::trace::NoopSpanExporter;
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

        let auth_header = match (&config.public_key, &config.secret_key) {
            (Some(public_key), Some(secret_key)) => {
                let raw = format!("{public_key}:{secret_key}");
                let encoded = base64::engine::general_purpose::STANDARD.encode(raw.as_bytes());
                let mut headers = HashMap::new();
                headers.insert("Authorization".to_string(), format!("Basic {encoded}"));
                Some(headers)
            }
            _ => None,
        };

        // tracer 初始化
        let trace_provider = if let Some(endpoint) = config.otel_exporter_endpoint.as_deref() {
            let trace_exporter_builder = opentelemetry_otlp::SpanExporter::builder()
                .with_http()
                .with_endpoint(endpoint)
                .with_timeout(Duration::from_secs(10));

            let trace_exporter = if let Some(auth_header) = auth_header.clone() {
                trace_exporter_builder.with_headers(auth_header).build()?
            } else {
                trace_exporter_builder.build()?
            };

            SdkTracerProvider::builder()
                .with_batch_exporter(trace_exporter)
                .with_resource(resource.clone())
                .build()
        } else {
            // 未配置 endpoint 时使用 noop exporter，span 照常生成并最终被丢弃。
            SdkTracerProvider::builder()
                .with_batch_exporter(NoopSpanExporter::new())
                .with_resource(resource.clone())
                .build()
        };

        global::set_tracer_provider(trace_provider.clone());

        // 设置metrics
        let meter_provider =
            if let Some(endpoint) = config.otel_exporter_metrics_endpoint.as_deref() {
                let metrics_exporter_builder = opentelemetry_otlp::MetricExporter::builder()
                    .with_http()
                    .with_endpoint(endpoint)
                    .with_timeout(Duration::from_secs(10));

                let metrics_exporter = if let Some(auth_header) = auth_header.clone() {
                    metrics_exporter_builder.with_headers(auth_header).build()?
                } else {
                    metrics_exporter_builder.build()?
                };

                let metrics_reader = PeriodicReader::builder(metrics_exporter)
                    .with_interval(Duration::from_secs(10))
                    .build();

                SdkMeterProvider::builder()
                    .with_reader(metrics_reader)
                    .with_resource(resource.clone())
                    .build()
            } else {
                // 未配置 endpoint 时不挂 reader，指标直接丢弃。
                SdkMeterProvider::builder()
                    .with_resource(resource.clone())
                    .build()
            };

        global::set_meter_provider(meter_provider.clone());

        // 设置logger
        let logger_provider = if let Some(endpoint) = config.otel_exporter_logs_endpoint.as_deref()
        {
            let logger_exporter_builder = opentelemetry_otlp::LogExporter::builder()
                .with_http()
                .with_endpoint(endpoint)
                .with_timeout(Duration::from_secs(10));

            let logger_exporter = if let Some(auth_header) = auth_header {
                logger_exporter_builder.with_headers(auth_header).build()?
            } else {
                logger_exporter_builder.build()?
            };

            SdkLoggerProvider::builder()
                .with_batch_exporter(logger_exporter)
                .with_resource(resource.clone())
                .build()
        } else {
            // 未配置 endpoint 时不挂 processor，日志记录直接丢弃。
            SdkLoggerProvider::builder().with_resource(resource).build()
        };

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
            trace_export = config.otel_exporter_endpoint.is_some(),
            metrics_export = config.otel_exporter_metrics_endpoint.is_some(),
            logs_export = config.otel_exporter_logs_endpoint.is_some(),
            "Telemetry initialized"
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
            eprintln!("Error shutting logger_provider : {e}");
        }

        if let Err(e) = self.meter_provider.shutdown() {
            eprintln!("Error shutting meter_provider : {e}");
        }
    }
}
