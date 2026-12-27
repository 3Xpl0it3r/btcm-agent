// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use std::panic::Location;

use thiserror::Error;

type ErrorLocation = &'static Location<'static>;

#[derive(Debug, Error)]
pub enum ToolError {
    #[error("工具调用失败: {message}（发生于 {location}）")]
    Other {
        message: String,
        location: ErrorLocation,
    },

    #[error("参数解析失败: {source}（发生于 {location}）")]
    ParseError {
        source: serde_json::Error,
        location: ErrorLocation,
    },
}

impl ToolError {
    #[track_caller]
    pub fn other(message: impl Into<String>) -> Self {
        Self::Other {
            message: message.into(),
            location: Location::caller(),
        }
    }

    #[track_caller]
    pub fn parse_error(source: serde_json::Error) -> Self {
        Self::ParseError {
            source,
            location: Location::caller(),
        }
    }
}

impl From<serde_json::Error> for ToolError {
    #[track_caller]
    fn from(source: serde_json::Error) -> Self {
        Self::ParseError {
            source,
            location: Location::caller(),
        }
    }
}
