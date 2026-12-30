// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

// https://github.com/open-telemetry/semantic-conventions-genai/docs/gen-ai/gen-ai-agent-spans.md
//

use std::ops::Deref;

use opentelemetry::trace::Status;
use tracing::Span;
use tracing_opentelemetry::OpenTelemetrySpanExt;

use crate::version::{AGENT_NAME, AGENT_VERSION};

pub fn trace_event(conversation_id: impl Into<String>, input: impl Into<String>) -> Span {
    let conversation_id = conversation_id.into();
    tracing::info_span!(
        "message",
        otel.name = %format!("{}.message.user", AGENT_NAME),
        otel.kind = "internal",
        langfuse.observation.type = "event",
        langfuse.session.id = %conversation_id,
        gen_ai.conversation.id = %conversation_id,
        langfuse.observation.input = %input.into(),
    )
}

// Agent span
pub struct AgentSpan(Span);
impl AgentSpan {
    pub fn make_span(conversation_id: impl Into<String>, name: impl Into<String>) -> Self {
        let conversation_id = conversation_id.into();
        let otel_name = format!("{}.{}", AGENT_NAME, name.into());
        Self(tracing::info_span!(
            "invoke_agent",
            otel.name = otel_name,
            otel.kind = "internal",
            gen_ai.operation.name = "invoke_agent",
            gen_ai.agent.name = AGENT_NAME,
            gen_ai.agent.description = tracing::field::Empty,
            gen_ai.agent.version = AGENT_VERSION,
            gen_ai.conversation.id = %conversation_id,
            gen_ai.input.messages = tracing::field::Empty,
            gen_ai.output.messages = tracing::field::Empty,
        ))
    }
}

impl AgentSpan {
    pub fn reocord_input_message(&self, input: impl Into<String>) {
        self.0.record("gen_ai.input.messages", input.into());
    }
    pub fn reocord_output_message(&self, output: impl Into<String>) {
        self.0.record("gen_ai.output.messages", output.into());
    }
    pub fn record_error(&self, err: impl std::fmt::Display) {
        self.0.set_status(Status::error(err.to_string()));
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
    pub fn make_span(conversation_id: impl Into<String>, model: impl Into<String>) -> Self {
        let conversation_id = conversation_id.into();
        let model = model.into();

        Self(tracing::info_span!(
            "llm",
            otel.name = %format!("{}.generation",AGENT_NAME),
            gen_ai.operation.name = "chat",
            gen_ai.provider.name = "openai",
            gen_ai.request.model = %model,
            gen_ai.conversation.id = %conversation_id,
            gen_ai.response.finish_reasons = tracing::field::Empty,
            gen_ai.usage.input_tokens = tracing::field::Empty,
            gen_ai.usage.output_tokens = tracing::field::Empty,
            gen_ai.input.messages = tracing::field::Empty,
            gen_ai.output.messages = tracing::field::Empty,
        ))
    }

    pub fn span(&self) -> Span {
        self.0.clone()
    }

    pub fn record_usage(&self, input_token: u64, output_token: u64) {
        self.0.record("gen_ai.usage.input_tokens", input_token);
        self.0.record("gen_ai.usage.output_tokens", output_token);
    }

    pub fn record_input_message(&self, input: impl Into<String>) {
        self.0.record("gen_ai.input.messages", input.into());
    }

    pub fn record_output_message(&self, output: impl Into<String>) {
        self.0.record("gen_ai.output.messages", output.into());
    }

    pub fn record_error(&self, err: impl std::fmt::Display) {
        self.0.set_status(Status::error(err.to_string()));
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
    pub fn make_span(conversation_id: impl Into<String>) -> Self {
        let conversation_id = conversation_id.into();

        Self(tracing::info_span!(
            "execute_tool",
            otel.name = "tool",
            otel.kind = "internal",
            gen_ai.operation.name = "execute_tool",
            gen_ai.tool.name = tracing::field::Empty,
            gen_ai.agent.name = "support-agent",
            gen_ai.conversation.id = %conversation_id,
            gen_ai.tool.call.id = tracing::field::Empty,
            gen_ai.tool.description = tracing::field::Empty,
            gen_ai.tool.type = tracing::field::Empty,
            gen_ai.tool.call.arguments = tracing::field::Empty,
            gen_ai.tool.call.result = tracing::field::Empty,
        ))
    }
}

impl ToolCallSpan {
    pub fn record_tool_name(&self, name: impl Into<String>) {
        self.0.record("gen_ai.tool.name", name.into());
    }
    pub fn record_tool_description(&self, desc: impl Into<String>) {
        self.0.record("gen_ai.tool.description", desc.into());
    }
    pub fn record_tool_argument(&self, args: impl Into<String>) {
        self.0.record("gen_ai.tool.call.arguments", args.into());
    }
    pub fn record_tool_result(&self, result: impl Into<String>) {
        self.0.record("gen_ai.tool.call.result", result.into());
    }

    pub fn record_err(&self, err: impl std::fmt::Display) {
        self.0.set_status(Status::error(err.to_string()));
    }
}

impl Deref for ToolCallSpan {
    type Target = Span;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
