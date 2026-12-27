// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.
use std::panic::Location;

use thiserror::Error;

type ErrorLocation = &'static Location<'static>;

#[derive(Debug, Error)]
pub enum SessionError {
    #[error("{source}")]
    IO {
        source: std::io::Error,
        location: ErrorLocation,
    },
    #[error("解析 session 文件失败: {source}（发生于 {location}）")]
    Parse {
        source: serde_json::Error,
        location: ErrorLocation,
    },
}

impl From<std::io::Error> for SessionError {
    #[track_caller]
    fn from(source: std::io::Error) -> Self {
        Self::IO {
            source,
            location: Location::caller(),
        }
    }
}

impl From<serde_json::Error> for SessionError {
    #[track_caller]
    fn from(source: serde_json::Error) -> Self {
        Self::Parse {
            source,
            location: Location::caller(),
        }
    }
}
