use std::panic::Location;

use thiserror::Error;

use crate::llm::error::LlmError;
use crate::mcp::error::McpError;
use crate::rag::error::RagError;
use crate::session::error::SessionError;
use crate::tools::error::ToolError;

type ErrorLocation = &'static Location<'static>;

#[derive(Debug, Error)]
pub enum AgentError {
    #[error("Agent 执行失败: {message}（发生于 {location}）")]
    Other {
        message: String,
        location: ErrorLocation,
    },
    #[error("超过最大推理步数 {max_steps}，仍未得到最终答案（发生于 {location}）")]
    MaxStepsExceeded {
        max_steps: u32,
        location: ErrorLocation,
    },
    #[error("io error: {source}（发生于 {location}）")]
    Io {
        source: std::io::Error,
        location: ErrorLocation,
    },
    #[error("{source}")]
    Tool {
        source: ToolError,
        location: ErrorLocation,
    },
    #[error("{source}")]
    Llm {
        source: LlmError,
        location: ErrorLocation,
    },
    #[error("{source}")]
    Mcp {
        source: McpError,
        location: ErrorLocation,
    },
    #[error("{source}")]
    Rag {
        source: RagError,
        location: ErrorLocation,
    },

    #[error("{source}")]
    Session {
        source: SessionError,
        location: ErrorLocation,
    },

    #[error("JSON 序列化失败: {source}（发生于 {location}）")]
    Json {
        source: serde_json::Error,
        location: ErrorLocation,
    },
}

// 打印堆栈信息

impl AgentError {
    #[track_caller]
    pub fn other(message: impl Into<String>) -> Self {
        Self::Other {
            message: message.into(),
            location: Location::caller(),
        }
    }

    #[track_caller]
    pub fn max_steps_exceeded(max_steps: u32) -> Self {
        Self::MaxStepsExceeded {
            max_steps,
            location: Location::caller(),
        }
    }
}

impl From<std::io::Error> for AgentError {
    #[track_caller]
    fn from(source: std::io::Error) -> Self {
        Self::Io {
            source,
            location: Location::caller(),
        }
    }
}

impl From<ToolError> for AgentError {
    #[track_caller]
    fn from(source: ToolError) -> Self {
        Self::Tool {
            source,
            location: Location::caller(),
        }
    }
}

impl From<LlmError> for AgentError {
    #[track_caller]
    fn from(source: LlmError) -> Self {
        Self::Llm {
            source,
            location: Location::caller(),
        }
    }
}

impl From<McpError> for AgentError {
    #[track_caller]
    fn from(source: McpError) -> Self {
        Self::Mcp {
            source,
            location: Location::caller(),
        }
    }
}

impl From<RagError> for AgentError {
    #[track_caller]
    fn from(source: RagError) -> Self {
        Self::Rag {
            source,
            location: Location::caller(),
        }
    }
}

impl From<SessionError> for AgentError {
    #[track_caller]
    fn from(source: SessionError) -> Self {
        Self::Session {
            source,
            location: Location::caller(),
        }
    }
}

impl From<serde_json::Error> for AgentError {
    #[track_caller]
    fn from(source: serde_json::Error) -> Self {
        Self::Json {
            source,
            location: Location::caller(),
        }
    }
}
