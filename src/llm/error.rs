// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use std::panic::Location;

use async_openai::error::OpenAIError;
use thiserror::Error;

type ErrorLocation = &'static Location<'static>;

#[derive(Debug, Error)]
pub enum LlmError {
    #[error("调用 openai 失败: {source}（发生于 {location}）")]
    OpenAi {
        source: Box<OpenAIError>,
        location: ErrorLocation,
    },
    #[error("HTTP 请求失败: {source}（发生于 {location}）")]
    Http {
        source: reqwest::Error,
        location: ErrorLocation,
    },
    #[error("模型调用失败: {message}（发生于 {location}）")]
    Other {
        message: String,
        location: ErrorLocation,
    },
    #[error("JSON 序列化失败: {source}（发生于 {location}）")]
    Json {
        source: serde_json::Error,
        location: ErrorLocation,
    },
}

impl LlmError {
    #[track_caller]
    pub fn other(message: impl Into<String>) -> Self {
        Self::Other {
            message: message.into(),
            location: Location::caller(),
        }
    }
}

// 手写 From 并标 #[track_caller]，? 自动转换时也能记录出错那一行
impl From<OpenAIError> for LlmError {
    #[track_caller]
    fn from(source: OpenAIError) -> Self {
        Self::OpenAi {
            source: Box::new(source),
            location: Location::caller(),
        }
    }
}

impl From<reqwest::Error> for LlmError {
    #[track_caller]
    fn from(source: reqwest::Error) -> Self {
        Self::Http {
            source,
            location: Location::caller(),
        }
    }
}

impl From<serde_json::Error> for LlmError {
    #[track_caller]
    fn from(source: serde_json::Error) -> Self {
        Self::Json {
            source,
            location: Location::caller(),
        }
    }
}
