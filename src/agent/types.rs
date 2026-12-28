// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use std::fmt;
use std::pin::Pin;

use futures::Stream;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::llm::Usage;

use super::error::AgentError;

#[derive(JsonSchema, Serialize, Deserialize, Debug)]
pub struct AgentInput {
    pub content: String,
}

impl AgentInput {
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
        }
    }

    pub fn content(&self) -> &str {
        &self.content
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct AgentOutput {
    pub id: String,
    pub content: String,
    pub structured: Option<serde_json::Value>,
    pub usage: Usage,
}

impl AgentOutput {
    pub fn new(id: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            content: content.into(),
            structured: None,
            usage: Usage::default(),
        }
    }

    pub fn text(id: impl Into<String>, content: impl Into<String>) -> Self {
        Self::new(id, content)
    }

    pub fn with_usage(mut self, usage: Usage) -> Self {
        self.usage = usage;
        self
    }

    pub fn content(&self) -> &str {
        &self.content
    }
}

impl fmt::Display for AgentOutput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.content)
    }
}

#[derive(Debug, Clone)]
pub enum StreamEvent {
    Text(String),
    Reasoning(String),
    ToolCall {
        id: String,
        name: String,
        arguments: String,
    },
    ToolResult {
        id: String,
        name: String,
        content: String,
        is_error: bool,
    },
    Done(AgentOutput),
}

pub type AgentStream<'a> = Pin<Box<dyn Stream<Item = Result<StreamEvent, AgentError>> + Send + 'a>>;
