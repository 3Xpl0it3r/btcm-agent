// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Debug)]
pub struct ToolSpec {
    pub name: String,
    pub description: String,
    // parameters 为 None 时省略字段。
    pub parameters: Option<Value>,
    // 是否要求模型严格按 schema 生成参数；默认 false。
    pub strict: bool,
}

impl ToolSpec {
    pub fn new(
        name: impl Into<String>,
        description: impl Into<String>,
        schema: impl Serialize,
    ) -> Self {
        Self {
            name: name.into(),
            description: description.into(),
            parameters: serde_json::to_value(schema)
                .ok()
                .filter(|value| value.is_object()),
            strict: false,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum ToolCallRequest {
    Function(FunctionCall),
    Custom(CustomToolCall),
}

impl ToolCallRequest {
    pub fn id(&self) -> &str {
        match self {
            ToolCallRequest::Function(call) => &call.id,
            ToolCallRequest::Custom(call) => &call.id,
        }
    }

    pub fn name(&self) -> &str {
        match self {
            ToolCallRequest::Function(call) => &call.name,
            ToolCallRequest::Custom(call) => &call.name,
        }
    }

    pub fn arguments(&self) -> &str {
        match self {
            ToolCallRequest::Function(call) => &call.arguments,
            ToolCallRequest::Custom(call) => &call.input,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct FunctionCall {
    pub id: String,
    pub name: String,
    pub arguments: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CustomToolCall {
    pub id: String,
    pub name: String,
    pub input: String,
}

#[derive(Clone, Debug, Default)]
pub struct ToolResponse {
    pub content: String,
}

impl ToolResponse {
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
        }
    }
}
