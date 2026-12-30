use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

use crate::tools::ToolCallRequest;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MessageRole {
    // system 系统提示词
    System,
    // 用户消息，保存任务，追问和补充要求
    User,
    // 模型的回复，包括文本和工具调用的请求. 这个消息放入到下一轮，模型就能读取到此前的回答和消息
    Assistant,
    Tool,
}

#[derive(Clone, Debug)]
pub enum MessageContent {
    Text(String),
    ToolRequest(ToolCallRequest),
    ToolResult {
        tool_call_id: String,
        content: String,
    },
}

// Messsage[#TODO] (shoule add some comments )
#[derive(Clone, Debug)]
pub struct Message {
    pub role: MessageRole,
    pub contents: Vec<MessageContent>,
}

impl Message {
    pub fn system(content: impl Into<String>) -> Self {
        Self {
            role: MessageRole::System,
            contents: vec![MessageContent::Text(content.into())],
        }
    }

    pub fn user(content: impl Into<String>) -> Self {
        Self {
            role: MessageRole::User,
            contents: vec![MessageContent::Text(content.into())],
        }
    }

    pub fn assistant(content: impl Into<String>) -> Self {
        Self {
            role: MessageRole::Assistant,
            contents: vec![MessageContent::Text(content.into())],
        }
    }

    pub fn assistant_with_tool_calls(
        content: impl Into<String>,
        tool_calls: Vec<ToolCallRequest>,
    ) -> Self {
        let content = content.into();
        let mut blocks = Vec::with_capacity(tool_calls.len() + 1);

        if !content.is_empty() {
            blocks.push(MessageContent::Text(content));
        }

        blocks.extend(tool_calls.into_iter().map(MessageContent::ToolRequest));

        Self {
            role: MessageRole::Assistant,
            contents: blocks,
        }
    }

    pub fn tool(tool_call_id: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            role: MessageRole::Tool,
            contents: vec![MessageContent::ToolResult {
                tool_call_id: tool_call_id.into(),
                content: content.into(),
            }],
        }
    }
}

impl Serialize for Message {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        use serde::ser::{Error as _, SerializeMap};

        let mut state = serializer.serialize_map(None)?;
        state.serialize_entry("role", &self.role)?;

        match self.role {
            MessageRole::System | MessageRole::User => {
                let content = collect_text::<S::Error>(&self.contents)?;
                state.serialize_entry("content", &content)?;
            }
            MessageRole::Assistant => {
                let mut text_parts = Vec::new();
                let mut tool_calls = Vec::new();

                for content in &self.contents {
                    match content {
                        MessageContent::Text(text) => text_parts.push(text.as_str()),
                        MessageContent::ToolRequest(request) => tool_calls.push(request),
                        MessageContent::ToolResult { .. } => {
                            return Err(S::Error::custom("assistant 消息不能包含工具结果"));
                        }
                    }
                }

                if text_parts.is_empty() {
                    state.serialize_entry("content", &Value::Null)?;
                } else {
                    state.serialize_entry("content", &text_parts.join("\n"))?;
                }

                if !tool_calls.is_empty() {
                    state.serialize_entry("tool_calls", &tool_calls)?;
                }
            }
            MessageRole::Tool => match self.contents.as_slice() {
                [
                    MessageContent::ToolResult {
                        tool_call_id,
                        content,
                    },
                ] => {
                    state.serialize_entry("tool_call_id", tool_call_id)?;
                    state.serialize_entry("content", content)?;
                }
                _ => return Err(S::Error::custom("tool 消息必须且只能包含一个工具结果")),
            },
        }

        state.end()
    }
}

impl<'de> Deserialize<'de> for Message {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        use serde::de::Error as _;

        let value = Value::deserialize(deserializer)?;
        let object = value
            .as_object()
            .ok_or_else(|| D::Error::custom("消息必须是 JSON 对象"))?;

        let role = object
            .get("role")
            .and_then(Value::as_str)
            .ok_or_else(|| D::Error::custom("消息缺少字符串 role 字段"))?;
        let role = match role {
            "system" => MessageRole::System,
            "user" => MessageRole::User,
            "assistant" => MessageRole::Assistant,
            "tool" => MessageRole::Tool,
            other => return Err(D::Error::custom(format!("未知的消息角色: {other}"))),
        };

        let contents = match role {
            MessageRole::System | MessageRole::User => {
                let content = object
                    .get("content")
                    .and_then(Value::as_str)
                    .ok_or_else(|| D::Error::custom("system/user 消息缺少字符串 content 字段"))?;
                vec![MessageContent::Text(content.to_string())]
            }
            MessageRole::Assistant => {
                let mut contents = Vec::new();

                match object.get("content") {
                    None | Some(Value::Null) => {}
                    Some(Value::String(content)) => {
                        contents.push(MessageContent::Text(content.clone()));
                    }
                    Some(_) => {
                        return Err(D::Error::custom(
                            "assistant 消息的 content 必须是字符串或 null",
                        ));
                    }
                }

                match object.get("tool_calls") {
                    None | Some(Value::Null) => {}
                    Some(tool_calls) => {
                        let tool_calls =
                            serde_json::from_value::<Vec<ToolCallRequest>>(tool_calls.clone())
                                .map_err(|error| {
                                    D::Error::custom(format!(
                                        "assistant 消息的 tool_calls 无效: {error}"
                                    ))
                                })?;
                        contents.extend(tool_calls.into_iter().map(MessageContent::ToolRequest));
                    }
                }

                contents
            }
            MessageRole::Tool => {
                let tool_call_id = object
                    .get("tool_call_id")
                    .and_then(Value::as_str)
                    .ok_or_else(|| D::Error::custom("tool 消息缺少字符串 tool_call_id 字段"))?;
                let content = object
                    .get("content")
                    .and_then(Value::as_str)
                    .ok_or_else(|| D::Error::custom("tool 消息缺少字符串 content 字段"))?;

                vec![MessageContent::ToolResult {
                    tool_call_id: tool_call_id.to_string(),
                    content: content.to_string(),
                }]
            }
        };

        Ok(Self { role, contents })
    }
}

fn collect_text<E>(contents: &[MessageContent]) -> Result<String, E>
where
    E: serde::ser::Error,
{
    let mut parts = Vec::new();
    for content in contents {
        match content {
            MessageContent::Text(text) => parts.push(text.as_str()),
            _ => return Err(E::custom("system/user 消息只能包含文本")),
        }
    }

    Ok(parts.join("\n"))
}

impl fmt::Display for MessageRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            MessageRole::System => "system",
            MessageRole::User => "user",
            MessageRole::Assistant => "assistant",
            MessageRole::Tool => "tool",
        };
        f.write_str(name)
    }
}

impl fmt::Display for MessageContent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MessageContent::Text(text) => f.write_str(text),
            MessageContent::ToolRequest(req) => {
                let (id, name, arguments) = match req {
                    ToolCallRequest::Function(call) => (&call.id, &call.name, &call.arguments),
                    ToolCallRequest::Custom(call) => (&call.id, &call.name, &call.input),
                };
                write!(f, "[tool_call id={id} name={name} args={arguments}]")
            }
            MessageContent::ToolResult {
                tool_call_id,
                content,
            } => write!(f, "[tool_result id={tool_call_id}] {content}"),
        }
    }
}

impl fmt::Display for Message {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let [MessageContent::Text(text)] = self.contents.as_slice() {
            return write!(f, "[{}] {text}", self.role);
        }

        write!(f, "[{}]", self.role)?;
        for content in &self.contents {
            write!(f, "\n  {content}")?;
        }
        Ok(())
    }
}
