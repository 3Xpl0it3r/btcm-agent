// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.
use std::panic::Location;

use thiserror::Error;
use btcm_agent::agent::error::AgentError;

type ErrorLocation = &'static Location<'static>;

#[derive(Debug, Error)]
pub enum GaiaEvalError {
    #[error("{source} (at {location})")]
    IO {
        source: std::io::Error,
        location: ErrorLocation,
    },
    #[error("{source} (at {location})")]
    Http {
        source: reqwest::Error,
        location: ErrorLocation,
    },
    #[error("{source} (at {location})")]
    Json {
        source: serde_json::Error,
        location: ErrorLocation,
    },
    #[error("{source} (at {location})")]
    Agent {
        source: AgentError,
        location: ErrorLocation,
    },
    #[error("{message} (at {location})")]
    Config {
        message: String,
        location: ErrorLocation,
    },
}

impl GaiaEvalError {
    #[track_caller]
    pub fn config(message: impl Into<String>) -> Self {
        Self::Config {
            message: message.into(),
            location: Location::caller(),
        }
    }
}

impl From<std::io::Error> for GaiaEvalError {
    #[track_caller]
    fn from(source: std::io::Error) -> Self {
        Self::IO {
            source,
            location: Location::caller(),
        }
    }
}

impl From<reqwest::Error> for GaiaEvalError {
    #[track_caller]
    fn from(source: reqwest::Error) -> Self {
        Self::Http {
            source,
            location: Location::caller(),
        }
    }
}

impl From<serde_json::Error> for GaiaEvalError {
    #[track_caller]
    fn from(source: serde_json::Error) -> Self {
        Self::Json {
            source,
            location: Location::caller(),
        }
    }
}

impl From<AgentError> for GaiaEvalError {
    #[track_caller]
    fn from(source: AgentError) -> Self {
        Self::Agent {
            source,
            location: Location::caller(),
        }
    }
}
