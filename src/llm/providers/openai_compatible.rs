// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use async_openai::Client as OpenAiClient;
use async_openai::config::OpenAIConfig;
use async_openai::types::chat::{
    ChatCompletionMessageCustomToolCall, ChatCompletionMessageToolCall,
    ChatCompletionMessageToolCalls, ChatCompletionRequestAssistantMessageArgs,
    ChatCompletionRequestMessage, ChatCompletionRequestSystemMessage,
    ChatCompletionRequestSystemMessageContent, ChatCompletionRequestToolMessageArgs,
    ChatCompletionRequestUserMessage, ChatCompletionRequestUserMessageContent,
    ChatCompletionResponseMessage, ChatCompletionStreamOptions, ChatCompletionTool,
    ChatCompletionTools, CompletionUsage, CreateChatCompletionRequest,
    CreateChatCompletionRequestArgs, CreateChatCompletionStreamResponse, CustomTool,
    FunctionCall as OpenAiFunctionCall, FunctionObject,
};
use async_trait::async_trait;
use futures::StreamExt;
use tracing::Instrument;

use crate::context::{Message, MessageContent, MessageRole};
use crate::llm::config::ModelProviderConfig;
use crate::llm::error::LlmError;
use crate::llm::{
    InvokeModelRequest, Model, ModelResponse, ModelStreamResponse, StreamResponseChunk,
    StreamToolCallChunk, Usage,
};
use crate::telemetry::span::LlmSpan;
use crate::tools::{CustomToolCall, FunctionCall, ToolCallRequest, ToolSpec};

const PROVIDER_NAME: &str = "openai-compatible";

pub(in crate::llm) struct OpenAiCompatibleProvider {
    client: OpenAiClient<OpenAIConfig>,
    model: String,
}

impl OpenAiCompatibleProvider {
    pub fn new(
        api_key: impl Into<String>,
        api_base: impl Into<String>,
        model: impl Into<String>,
    ) -> Self {
        let client = OpenAiClient::with_config(
            OpenAIConfig::default()
                .with_api_key(api_key)
                .with_api_base(api_base),
        );
        Self {
            client,
            model: model.into(),
        }
    }

    fn build_openai_request(
        &self,
        request: &InvokeModelRequest,
    ) -> Result<CreateChatCompletionRequest, LlmError> {
        let mut api_messages = Vec::with_capacity(request.messages.len());

        for message in &request.messages {
            api_messages.extend(message_to_openai_messages(message)?);
        }

        let mut request_builder = CreateChatCompletionRequestArgs::default();
        request_builder.model(&self.model).messages(api_messages);

        if !request.tools.is_empty() {
            request_builder.tools(tool_specs_to_chat_completion_tools(&request.tools));
        }

        Ok(request_builder.build()?)
    }
}

impl From<ModelProviderConfig> for OpenAiCompatibleProvider {
    fn from(base_config: ModelProviderConfig) -> Self {
        Self::new(
            base_config.api_key,
            base_config.api_base,
            base_config.model_id,
        )
    }
}

#[async_trait]
impl Model for OpenAiCompatibleProvider {
    async fn invoke(&self, request: InvokeModelRequest) -> Result<ModelResponse, LlmError> {
        // telemerry, 主动延迟1ms, 强制让model invoke的span排位到下面
        tokio::time::sleep(std::time::Duration::from_millis(1)).await;
        let span = LlmSpan::make_span(&request.conversaion_id, &self.model);
        span.record_input_message(
            serde_json::to_string(&request.messages).inspect_err(|e| span.record_error(e))?,
        );

        let request = self
            .build_openai_request(&request)
            .inspect_err(|e| span.record_error(e))?;

        let completion = self
            .client
            .chat()
            .create(request)
            .await
            .inspect_err(|err| {
                span.record_error(err.to_string());
            })?;

        let usage = completion
            .usage
            .as_ref()
            .map_or_else(Usage::default, Usage::from);

        span.record_usage(usage.input_tokens, usage.output_tokens);

        let Some(choice) = completion.choices.into_iter().next() else {
            return Err(LlmError::other("模型没有返回内容"));
        };

        let response = openai_response_message_to_model_response(choice.message, usage);
        span.record_output_message(
            serde_json::to_string(&response).inspect_err(|e| span.record_error(e))?,
        );

        Ok(response)
    }

    async fn invoke_streamable(
        &self,
        request: InvokeModelRequest,
    ) -> Result<ModelStreamResponse, LlmError> {
        let mut request = self.build_openai_request(&request)?;
        request.stream = Some(true);
        request.stream_options = Some(ChatCompletionStreamOptions {
            include_usage: Some(true),
            include_obfuscation: Some(false),
        });

        let stream = self.client.chat().create_stream(request).await?;

        Ok(Box::pin(stream.filter_map(|item| async move {
            match item {
                Ok(chunk) => openai_stream_chunk_to_stream_response_chunk(chunk).map(Ok),
                Err(err) => Some(Err(LlmError::from(err))),
            }
        })))
    }
}

fn message_to_openai_messages(
    message: &Message,
) -> Result<Vec<ChatCompletionRequestMessage>, LlmError> {
    match message.role {
        MessageRole::System => {
            let content = message_contents_to_text(&message.contents, "system")?;
            Ok(vec![
                ChatCompletionRequestSystemMessage::from(
                    ChatCompletionRequestSystemMessageContent::from(content),
                )
                .into(),
            ])
        }
        MessageRole::User => {
            let content = message_contents_to_text(&message.contents, "user")?;
            Ok(vec![
                ChatCompletionRequestUserMessage::from(
                    ChatCompletionRequestUserMessageContent::from(content),
                )
                .into(),
            ])
        }
        MessageRole::Assistant => {
            let mut content = String::new();
            let mut tool_calls = Vec::new();

            for block in &message.contents {
                match block {
                    MessageContent::Text(text) => content.push_str(text),
                    MessageContent::ToolRequest(tool_call) => {
                        tool_calls.push(tool_call_request_to_openai_tool_call(tool_call));
                    }
                    MessageContent::ToolResult { .. } => {
                        return Err(LlmError::other(
                            "assistant 消息不能包含工具结果".to_string(),
                        ));
                    }
                }
            }

            let mut builder = ChatCompletionRequestAssistantMessageArgs::default();

            if !content.is_empty() {
                builder.content(content);
            }

            if !tool_calls.is_empty() {
                builder.tool_calls(tool_calls);
            }

            Ok(vec![builder.build()?.into()])
        }
        MessageRole::Tool => message
            .contents
            .iter()
            .map(|block| match block {
                MessageContent::ToolResult {
                    tool_call_id,
                    content,
                } => Ok(ChatCompletionRequestToolMessageArgs::default()
                    .tool_call_id(tool_call_id.clone())
                    .content(content.clone())
                    .build()?
                    .into()),
                _ => Err(LlmError::other("tool 消息只能包含工具结果".to_string())),
            })
            .collect(),
    }
}

fn message_contents_to_text(content: &[MessageContent], role: &str) -> Result<String, LlmError> {
    let mut parts = Vec::with_capacity(content.len());

    for block in content {
        match block {
            MessageContent::Text(text) => parts.push(text.as_str()),
            _ => {
                return Err(LlmError::other(format!("{role} 消息只能包含文本")));
            }
        }
    }

    Ok(parts.join("\n"))
}

fn tool_call_request_to_openai_tool_call(
    request: &ToolCallRequest,
) -> ChatCompletionMessageToolCalls {
    match request {
        ToolCallRequest::Function(call) => {
            ChatCompletionMessageToolCalls::Function(ChatCompletionMessageToolCall {
                id: call.id.clone(),
                function: OpenAiFunctionCall {
                    name: call.name.clone(),
                    arguments: call.arguments.clone(),
                },
            })
        }
        ToolCallRequest::Custom(call) => {
            ChatCompletionMessageToolCalls::Custom(ChatCompletionMessageCustomToolCall {
                id: call.id.clone(),
                custom_tool: CustomTool {
                    name: call.name.clone(),
                    input: call.input.clone(),
                },
            })
        }
    }
}

fn tool_specs_to_chat_completion_tools(tools: &[ToolSpec]) -> Vec<ChatCompletionTools> {
    tools
        .iter()
        .map(|tool| {
            ChatCompletionTools::Function(ChatCompletionTool {
                function: FunctionObject {
                    name: tool.name.clone(),
                    description: Some(tool.description.clone()),
                    parameters: tool.parameters.clone(),
                    strict: tool.strict.then_some(true),
                },
            })
        })
        .collect()
}

fn openai_response_message_to_model_response(
    message: ChatCompletionResponseMessage,
    usage: Usage,
) -> ModelResponse {
    ModelResponse {
        content: message.content.unwrap_or_default(),
        usage,
        tool_calls: message
            .tool_calls
            .map(|calls| openai_tool_calls_to_tool_requests(&calls))
            .unwrap_or_default(),
    }
}

fn openai_tool_calls_to_tool_requests(
    tool_calls: &[ChatCompletionMessageToolCalls],
) -> Vec<ToolCallRequest> {
    tool_calls
        .iter()
        .map(|tool_call| match tool_call {
            ChatCompletionMessageToolCalls::Function(call) => {
                ToolCallRequest::Function(FunctionCall {
                    id: call.id.clone(),
                    name: call.function.name.clone(),
                    arguments: call.function.arguments.clone(),
                })
            }
            ChatCompletionMessageToolCalls::Custom(call) => {
                ToolCallRequest::Custom(CustomToolCall {
                    id: call.id.clone(),
                    name: call.custom_tool.name.clone(),
                    input: call.custom_tool.input.clone(),
                })
            }
        })
        .collect()
}

fn openai_stream_chunk_to_stream_response_chunk(
    chunk: CreateChatCompletionStreamResponse,
) -> Option<StreamResponseChunk> {
    let mut response = StreamResponseChunk {
        usage: chunk.usage.as_ref().map(Usage::from),
        ..Default::default()
    };

    // 带 usage 的尾帧没有 choices，这里自然跳过
    if let Some(choice) = chunk.choices.into_iter().next() {
        let delta = choice.delta;
        response.content = delta.content.unwrap_or_default();
        response.tool_calls = delta
            .tool_calls
            .unwrap_or_default()
            .into_iter()
            .map(|call| StreamToolCallChunk {
                index: call.index,
                id: call.id,
                name: call
                    .function
                    .as_ref()
                    .and_then(|function| function.name.clone()),
                arguments: call.function.and_then(|function| function.arguments),
            })
            .collect();
    }

    let empty =
        response.content.is_empty() && response.tool_calls.is_empty() && response.usage.is_none();

    (!empty).then_some(response)
}

impl From<&CompletionUsage> for Usage {
    fn from(completion_usage: &CompletionUsage) -> Self {
        Usage {
            input_tokens: completion_usage.prompt_tokens as u64,
            output_tokens: completion_usage.completion_tokens as u64,
            total_tokens: completion_usage.total_tokens as u64,
            cached_input_tokens: completion_usage
                .prompt_tokens_details
                .as_ref()
                .and_then(|details| details.cached_tokens)
                .unwrap_or_default() as u64,
            reasoning_tokens: completion_usage
                .completion_tokens_details
                .as_ref()
                .and_then(|details| details.reasoning_tokens)
                .unwrap_or_default() as u64,
        }
    }
}
