// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use std::panic::Location;

use thiserror::Error;

use crate::agent::error::AgentError;

type ErrorLocation = &'static Location<'static>;

#[derive(Debug, Error)]
pub enum TeamError {
    #[error("{source}")]
    Agent {
        source: AgentError,
        location: ErrorLocation,
    },

    #[error("Team 执行失败: {message}（发生于 {location}）")]
    Other {
        message: String,
        location: ErrorLocation,
    },
}

impl TeamError {
    #[track_caller]
    pub fn other(message: impl Into<String>) -> Self {
        Self::Other {
            message: message.into(),
            location: Location::caller(),
        }
    }
}

impl From<AgentError> for TeamError {
    #[track_caller]
    fn from(source: AgentError) -> Self {
        Self::Agent {
            source,
            location: Location::caller(),
        }
    }
}
