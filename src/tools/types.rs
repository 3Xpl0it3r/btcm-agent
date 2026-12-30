// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{Value, json};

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

#[derive(Clone, Debug)]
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

// openai风格

impl Serialize for ToolCallRequest {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let value = match self {
            ToolCallRequest::Function(call) => json!({
                "id": &call.id,
                "type": "function",
                "function": {
                    "name": &call.name,
                    "arguments": &call.arguments,
                },
            }),
            ToolCallRequest::Custom(call) => json!({
                "id": &call.id,
                "type": "custom",
                "custom": {
                    "name": &call.name,
                    "input": &call.input,
                },
            }),
        };

        value.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for ToolCallRequest {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        use serde::de::Error as _;

        let value = Value::deserialize(deserializer)?;
        let object = value
            .as_object()
            .ok_or_else(|| D::Error::custom("必须是object 对象"))?;
        let id = object
            .get("id")
            .and_then(Value::as_str)
            .ok_or_else(|| D::Error::custom("toolcall 缺少字段: 'id'"))?;
        let call_type = object
            .get("type")
            .and_then(Value::as_str)
            .ok_or_else(|| D::Error::custom("toolcall 缺少字段:'type'"))?;

        match call_type {
            "function" => {
                let function = object
                    .get("function")
                    .and_then(Value::as_object)
                    .ok_or_else(|| D::Error::custom("toolcall 缺少字段: 'function'"))?;
                let name = function
                    .get("name")
                    .and_then(Value::as_str)
                    .ok_or_else(|| D::Error::custom("toolcall 缺少字段: 'name'"))?;
                let arguments = function
                    .get("arguments")
                    .and_then(Value::as_str)
                    .ok_or_else(|| D::Error::custom("toolcall 缺少字段: 'arguments'"))?;

                Ok(ToolCallRequest::Function(FunctionCall {
                    id: id.to_string(),
                    name: name.to_string(),
                    arguments: arguments.to_string(),
                }))
            }
            "custom" => {
                let custom = object
                    .get("custom")
                    .and_then(Value::as_object)
                    .ok_or_else(|| D::Error::custom("custom 缺少字段: custom "))?;
                let name = custom
                    .get("name")
                    .and_then(Value::as_str)
                    .ok_or_else(|| D::Error::custom("custom 缺少字段: 'name'"))?;
                let input = custom
                    .get("input")
                    .and_then(Value::as_str)
                    .ok_or_else(|| D::Error::custom("custom 缺少字段: 'input'"))?;

                Ok(ToolCallRequest::Custom(CustomToolCall {
                    id: id.to_string(),
                    name: name.to_string(),
                    input: input.to_string(),
                }))
            }
            other => Err(D::Error::custom(format!("未知的工具调用类型: {other}"))),
        }
    }
}
