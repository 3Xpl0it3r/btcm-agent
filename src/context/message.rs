use std::fmt;

use serde::{Deserialize, Serialize};

use crate::tools::ToolCallRequest;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MessageRole {
    // system 系统提示词
    System,
    // 用户消息，保存任务，追问和补充要求
    User,
    // 模型的回复，包括文本和工具调用的请求. 这个消息放入到下一轮，模型就能读取到此前的回答和消息
    Assistant,
    Tool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum MessageContent {
    Text(String),
    ToolRequest(ToolCallRequest),
    ToolResult {
        tool_call_id: String,
        content: String,
    },
}

// Messsage[#TODO] (shoule add some comments )
#[derive(Clone, Debug, Serialize, Deserialize)]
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
