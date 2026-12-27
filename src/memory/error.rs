// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use std::panic::Location;

use thiserror::Error;

type ErrorLocation = &'static Location<'static>;

#[derive(Debug, Error)]
pub enum MemoryError {
    #[error("记忆操作失败: {message}（发生于 {location}）")]
    Other {
        message: String,
        location: ErrorLocation,
    },

    #[error("记忆条目不存在: {id}（发生于 {location}）")]
    NotFound { id: String, location: ErrorLocation },

    #[error("记忆条目与已有记录冲突: {existing_id}（发生于 {location}）")]
    Conflict {
        existing_id: String,
        location: ErrorLocation,
    },
}

impl MemoryError {
    #[track_caller]
    pub fn other(message: impl Into<String>) -> Self {
        Self::Other {
            message: message.into(),
            location: Location::caller(),
        }
    }

    #[track_caller]
    pub fn not_found(id: impl Into<String>) -> Self {
        Self::NotFound {
            id: id.into(),
            location: Location::caller(),
        }
    }

    #[track_caller]
    pub fn conflict(existing_id: impl Into<String>) -> Self {
        Self::Conflict {
            existing_id: existing_id.into(),
            location: Location::caller(),
        }
    }
}
