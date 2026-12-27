// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use std::panic::Location;

use thiserror::Error;

type ErrorLocation = &'static Location<'static>;

#[derive(Debug, Error)]
pub enum RagError {
    #[error("RAG 操作失败: {message}（发生于 {location}）")]
    Other {
        message: String,
        location: ErrorLocation,
    },
}

impl RagError {
    #[track_caller]
    pub fn other(message: impl Into<String>) -> Self {
        Self::Other {
            message: message.into(),
            location: Location::caller(),
        }
    }
}
