// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.
mod config;
mod error;
mod init;

pub mod span;
pub use config::TelemetryConfig;
pub use error::TelemetryError;
pub use init::TelemetryGuard;
