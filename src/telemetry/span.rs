// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

// https://github.com/open-telemetry/semantic-conventions-genai/docs/gen-ai/gen-ai-agent-spans.md
//

use std::ops::Deref;

use tracing::Span;

// Agent span
pub struct AgentSpan(Span);
impl AgentSpan {
    pub fn make_span(conversation_id: impl Into<String>) -> Self {
        let conversation_id = conversation_id.into();
        Self(tracing::info_span!(
            "invoke_agent",
            otel.name = "invoke_agent support-agent",
            otel.kind = "internal",
            gen_ai.operation.name = "invoke_agent",
            gen_ai.agent.name = "support-agent",
            gen_ai.agent.description = tracing::field::Empty,
            gen_ai.agent.version = "1.0.0",
            gen_ai.conversation.id = %conversation_id,
            gen_ai.request.max_tokens = tracing::field::Empty,
            gen_ai.request.temperature = tracing::field::Empty,
            gen_ai.request.stop_sequences = tracing::field::Empty,
            gen_ai.response.finish_reasons = tracing::field::Empty,
            gen_ai.usage.input_tokens = tracing::field::Empty,
            gen_ai.usage.output_tokens = tracing::field::Empty,
            gen_ai.input.messages = tracing::field::Empty,
            gen_ai.output.messages = tracing::field::Empty,
            error.type = tracing::field::Empty,
        ))
    }
}

impl From<AgentSpan> for Span {
    fn from(span: AgentSpan) -> Self {
        span.0
    }
}

impl Deref for AgentSpan {
    type Target = Span;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

// LLm span
pub struct LlmSpan(Span);

impl LlmSpan {
    pub fn new(conversation_id: impl Into<String>, model: impl Into<String>) -> Self {
        let conversation_id = conversation_id.into();
        let model = model.into();

        Self(tracing::info_span!(
            "chat",
            otel.name = %format!("chat {}", model),
            otel.kind = "client",
            gen_ai.operation.name = "chat",
            gen_ai.provider.name = "openai",
            gen_ai.request.model = %model,
            gen_ai.conversation.id = %conversation_id,
            gen_ai.response.id = tracing::field::Empty,
            gen_ai.response.finish_reasons = tracing::field::Empty,
            gen_ai.usage.input_tokens = tracing::field::Empty,
            gen_ai.usage.output_tokens = tracing::field::Empty,
            gen_ai.input.messages = tracing::field::Empty,
            gen_ai.output.messages = tracing::field::Empty,
            gen_ai.system_instructions = tracing::field::Empty,
            error.type = tracing::field::Empty,
        ))
    }

    pub fn span(&self)->Span {
        self.0.clone()
    }

    pub fn record_usage(&self, input_token: u64, output_token: u64) {
        self.0
            .record("gen_ai.usage.input_tokens", input_token);
        self.0
            .record("gen_ai.usage.output_tokens", output_token);
    }

    pub fn record_input_message(&self, input_messages: impl Into<String>) {
        self.0
            .record("gen_ai.input.messages", input_messages.into());
    }

    pub fn record_output_message(&self, output_message: impl Into<String>) {
        self.0
            .record("gen_ai.output.messages", output_message.into());
    }
}

impl From<LlmSpan> for Span {
    fn from(span: LlmSpan) -> Self {
        span.0
    }
}

impl Deref for LlmSpan {
    type Target = Span;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

// toolcall相关的span

pub struct ToolCallSpan(Span);

impl ToolCallSpan {
    pub fn build(tool_name: impl Into<String>) -> Span {
        let tool_name = tool_name.into();

        tracing::info_span!(
            "execute_tool",
            otel.name = %format!("execute_tool {}", tool_name),
            otel.kind = "internal",
            gen_ai.operation.name = "execute_tool",
            gen_ai.tool.name = %tool_name,
            gen_ai.agent.name = "support-agent",
            gen_ai.tool.call.id = tracing::field::Empty,
            gen_ai.tool.description = tracing::field::Empty,
            gen_ai.tool.type = tracing::field::Empty,
            gen_ai.tool.call.arguments = tracing::field::Empty,
            gen_ai.tool.call.result = tracing::field::Empty,
            error.type = tracing::field::Empty,
        )
    }
}

impl Deref for ToolCallSpan {
    type Target = Span;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
