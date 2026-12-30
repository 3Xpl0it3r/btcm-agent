// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use std::pin::Pin;

use futures::Stream;
use serde::Serialize;

use crate::context::Message;
use crate::tools::{ToolCallRequest, ToolSpec};

use super::error::LlmError;

// 大模型流式响应
pub type ModelStreamResponse =
    Pin<Box<dyn Stream<Item = Result<StreamResponseChunk, LlmError>> + Send>>;

// 大模型请求
#[derive(Default, Clone)]
pub struct InvokeModelRequest {
    pub conversaion_id: String,
    pub messages: Vec<Message>,
    pub tools: Vec<ToolSpec>,
}

impl InvokeModelRequest {
    pub fn new(
        conversation_id: impl Into<String>,
        messages: impl Into<Vec<Message>>,
        tools: impl Into<Vec<ToolSpec>>,
    ) -> Self {
        Self {
            conversaion_id: conversation_id.into(),
            messages: messages.into(),
            tools: tools.into(),
        }
    }
}

// 大模型响应
#[derive(Default)]
pub struct ModelResponse {
    pub content: String,
    pub usage: Usage,
    pub tool_calls: Vec<ToolCallRequest>,
}

// 大模型流式响应分块
#[derive(Default, Clone, Debug)]
pub struct StreamResponseChunk {
    pub content: String,
    pub reasoning: String,
    pub tool_calls: Vec<StreamToolCallChunk>,
    pub usage: Option<Usage>,
}

#[derive(Default, Clone, Debug)]
pub struct StreamToolCallChunk {
    pub index: u32,
    pub id: Option<String>,
    pub name: Option<String>,
    pub arguments: Option<String>,
}

// 大模型Token消耗
#[derive(Default, Clone, Debug, Serialize)]
pub struct Usage {
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub total_tokens: u64,
    pub cached_input_tokens: u64,
    pub reasoning_tokens: u64,
}

impl Usage {
    // 累计多次调用的 token 消耗
    pub fn accumulate(&mut self, other: &Usage) {
        self.input_tokens += other.input_tokens;
        self.output_tokens += other.output_tokens;
        self.total_tokens += other.total_tokens;
        self.cached_input_tokens += other.cached_input_tokens;
        self.reasoning_tokens += other.reasoning_tokens;
    }
}

// 针对span 输出trace  信息
impl Serialize for ModelResponse {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeMap;

        let mut state = serializer.serialize_map(None)?;
        state.serialize_entry("role", "assistant")?;

        let content = (!self.content.is_empty()).then_some(self.content.as_str());
        state.serialize_entry("content", &content)?;

        if !self.tool_calls.is_empty() {
            state.serialize_entry("tool_calls", &self.tool_calls)?;
        }

        state.end()
    }
}
