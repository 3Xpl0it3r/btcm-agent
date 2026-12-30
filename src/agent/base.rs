// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use std::borrow::Cow;
use std::sync::Arc;

use futures::StreamExt;
use tracing::Instrument;

use crate::context::Message;
use crate::llm::{InvokeModelRequest, Model, Usage};
use crate::memory::MemoryStore;
use crate::telemetry::span::{AgentSpan, ToolCallSpan, trace_event};
use crate::tools::ToolBox;
use crate::tools::{FunctionCall, ToolCallRequest, ToolResponse};

use super::context::RunContext;
use super::error::AgentError;
use super::output_tool::OUTPUT_TOOL_NAME;
use super::types::{AgentOutput, AgentStream, StreamEvent};

const DEFAULT_MAX_STEPS: u32 = 10;
const DEFAULT_MAX_TOOL_RESULT_CHARS: usize = 4000;

// BaseAgent, Agent最小单元
pub(super) struct BaseAgent {
    // agent自己的id
    pub(super) id: String,
    pub(super) system_prompt: String,
    pub(super) max_steps: u32,
    pub(super) max_tool_result_chars: usize,
    pub(super) llm: Arc<dyn Model>,
    pub(super) toolbox: Arc<ToolBox>,
    pub(super) memory: Option<Arc<MemoryStore>>,
}

impl BaseAgent {
    pub fn new(
        id: impl Into<String>,
        llm: Arc<dyn Model>,
        system_prompts: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            system_prompt: system_prompts.into(),
            max_steps: DEFAULT_MAX_STEPS,
            max_tool_result_chars: DEFAULT_MAX_TOOL_RESULT_CHARS,
            llm,
            toolbox: Arc::new(ToolBox::default()),
            memory: None,
        }
    }

    // 非流式执行
    pub async fn run(&self, ctx: &RunContext, input: Message) -> Result<AgentOutput, AgentError> {
        // otel
        let span = AgentSpan::make_span(&self.id, "run");
        span.reocord_input_message(serde_json::to_string(&input)?);
        span.in_scope(|| {
            drop(trace_event(
                &self.id,
                serde_json::to_string(&input).unwrap_or_default(),
            ));
        });

        let tools_spec = self.toolbox.list();

        let mut history = Vec::new();

        let session = ctx
            .session
            .as_ref()
            .map(|s| s.load())
            .transpose()?
            .unwrap_or_default();
        if session.is_empty() {
            history.push(Message::system(&self.system_prompt));
            history.extend(load_memory(self.memory.as_deref()));
        } else {
            history.extend(session);
        };

        history.push(input.clone());

        let mut usage = Usage::default();

        for _ in 1..=self.max_steps {
            let invoke_request =
                InvokeModelRequest::new(&self.id, history.clone(), tools_spec.clone());
            let model_response = self
                .llm
                .invoke(invoke_request)
                .instrument(span.clone())
                .await
                .inspect_err(|e| span.record_error(e))?;

            usage.accumulate(&model_response.usage);

            if model_response.tool_calls.is_empty() {
                let output = final_answer(self.id.clone(), &model_response.content)
                    .inspect_err(|e| span.record_error(e))
                    .inspect(|result| span.reocord_output_message(&result.content))?
                    .with_usage(usage);

                // 运行结束，压缩session，只保留当前用户提问，已经大模型反馈信息
                let compacted_history = vec![
                    Message::system(&self.system_prompt),
                    input.clone(),
                    Message::assistant(&output.content),
                ];
                ctx.session
                    .as_ref()
                    .map(|s| s.persistent(&compacted_history));
                return Ok(output);
            }

            let assistant_message = Message::assistant_with_tool_calls(
                model_response.content,
                model_response.tool_calls.clone(),
            );

            let mut step_messages = vec![assistant_message];

            for tool_call in model_response.tool_calls {
                let call_id = tool_call.id().to_string();
                let is_output = tool_call.name() == OUTPUT_TOOL_NAME;
                match execute_tool(&self.id, &self.toolbox, tool_call)
                    .instrument(span.clone())
                    .await
                {
                    Ok(resp) if is_output => {
                        let value: serde_json::Value = serde_json::from_str(&resp.content)?;
                        let output = AgentOutput {
                            id: self.id.clone(),
                            content: value.to_string(),
                            structured: Some(value),
                            usage,
                        };
                        let compacted_history = vec![
                            Message::system(&self.system_prompt),
                            input.clone(),
                            Message::assistant(&output.content),
                        ];
                        ctx.session
                            .as_ref()
                            .map(|s| s.persistent(&compacted_history));
                        span.reocord_output_message(output.content.clone());
                        return Ok(output);
                    }
                    Ok(resp) => {
                        let result =
                            truncate(&resp.content, self.max_tool_result_chars).into_owned();
                        step_messages.push(Message::tool(call_id, result));
                    }
                    Err(err) => {
                        let result =
                            truncate(&err.to_string(), self.max_tool_result_chars).into_owned();
                        step_messages.push(Message::tool(call_id, result));
                    }
                }
            }

            history.extend(step_messages);
            // 姜session信息缓存下来
            ctx.session.as_ref().map(|s| s.persistent(&history));
        }

        let err = AgentError::max_steps_exceeded(self.max_steps);
        span.record_error(err.to_string());
        Err(err)
    }

    pub fn run_stream(&self, ctx: &RunContext, input: Message) -> AgentStream<'_> {
        let model = Arc::clone(&self.llm);
        let tools = Arc::clone(&self.toolbox);
        let max_steps = self.max_steps;
        let max_tool_result_chars = self.max_tool_result_chars;
        let system_prompt = self.system_prompt.clone();
        let memory = self.memory.clone();
        let agent_id = self.id.clone();
        let session = ctx.session.clone();

        Box::pin(async_stream::try_stream! {
            let tools_spec = tools.list();
            // 有 session 加载 session，没有 session 加载长期记忆
            let mut history = Vec::new();
            let loaded_session = session
                .as_ref()
                .map(|s| s.load())
                .transpose()?
                .unwrap_or_default();
            if loaded_session.is_empty() {
                history.push(Message::system(&system_prompt));
                history.extend(load_memory(memory.as_deref()));
            } else {
                history.extend(loaded_session);
            };

            history.push(input.clone());


            let mut usage = Usage::default();

            for _ in 1..=max_steps {
                let invoke_request = InvokeModelRequest::new(&self.id,history.clone(), tools_spec.clone());
                let mut stream_response = model.invoke_streamable(invoke_request).await?;

                let mut content = String::new();
                let mut pending: Vec<FunctionCall> = Vec::new();

                while let Some(item) = stream_response.next().await {
                    let delta = item?;

                    if let Some(chunk_usage) = &delta.usage {
                        usage.accumulate(chunk_usage);
                    }

                    if !delta.reasoning.is_empty() {
                        yield StreamEvent::Reasoning(delta.reasoning);
                    }

                    if !delta.content.is_empty() {
                        content.push_str(&delta.content);
                        yield StreamEvent::Text(delta.content);
                    }

                    for chunk in delta.tool_calls {
                        let index = chunk.index as usize;
                        if pending.len() <= index {
                            pending.resize_with(index + 1, FunctionCall::default);
                        }
                        let slot = &mut pending[index];

                        if let Some(id) = chunk.id {
                            slot.id = id;
                        }
                        if let Some(name) = chunk.name {
                            slot.name = name;
                        }
                        if let Some(args) = chunk.arguments {
                            slot.arguments.push_str(&args);
                        }
                    }
                }

                let tool_calls: Vec<ToolCallRequest> = pending
                    .into_iter()
                    .filter(|call| !call.name.is_empty())
                    .map(ToolCallRequest::Function)
                    .collect();

                if tool_calls.is_empty() {
                    let output = final_answer(agent_id.clone(), &content)?
                        .with_usage(usage);
                    // 运行结束，压缩session，只保留当前用户提问，已经大模型反馈信息
                    let compacted_history = vec![
                        Message::system(&system_prompt),
                        input.clone(),
                        Message::assistant(&output.content),
                    ];
                    session
                        .as_ref()
                        .map(|s| s.persistent(&compacted_history));

                    yield StreamEvent::Done(output);
                    return;
                }

                let assistant_message =
                    Message::assistant_with_tool_calls(content, tool_calls.clone());
                history.push(assistant_message);

                for call in tool_calls {
                    let (id, name, arguments) = match call {
                        ToolCallRequest::Function(ref call) => (
                            call.id.clone(),
                            call.name.clone(),
                            call.arguments.clone(),
                        ),
                        ToolCallRequest::Custom(ref call) => {
                            (call.id.clone(), call.name.clone(), call.input.clone())
                        }
                    };
                    let is_output = name == OUTPUT_TOOL_NAME;

                    yield StreamEvent::ToolCall {
                        id: id.clone(),
                        name: name.clone(),
                        arguments,
                    };

                    // 工具失败不中断流程，把错误文本喂回模型。
                    let (result, is_error) = match execute_tool(&agent_id,&tools, call).await {
                        Ok(resp) => (resp.content, false),
                        Err(err) => (err.to_string(), true),
                    };

                    if is_output && !is_error {
                        let value: serde_json::Value = serde_json::from_str(&result).map_err(
                            |err| {
                                AgentError::other(format!("交卷工具返回值不是合法 JSON: {err}"))
                            },
                        )?;
                        let output = AgentOutput {
                            id: agent_id.clone(),
                            content: value.to_string(),
                            structured: Some(value),
                            usage,
                        };
                        let compacted_history = vec![
                            Message::system(&system_prompt),
                            input.clone(),
                            Message::assistant(&output.content),
                        ];
                        session
                            .as_ref()
                            .map(|s| s.persistent(&compacted_history));

                        yield StreamEvent::ToolResult {
                            id,
                            name,
                            content: result,
                            is_error,
                        };
                        yield StreamEvent::Done(output);
                        return;
                    }

                    let tool_message =
                        Message::tool(id.clone(), truncate(&result, max_tool_result_chars));
                    history.push(tool_message);

                    yield StreamEvent::ToolResult {
                        id,
                        name,
                        content: result,
                        is_error,
                    };
                }
            }

            Err(AgentError::max_steps_exceeded(max_steps))?;
        })
    }
}

// 从memory里面加载记忆
fn load_memory(memory: Option<&MemoryStore>) -> Vec<Message> {
    let Some(memory) = memory else {
        return Vec::new();
    };

    match memory.prompts() {
        Ok(prompts) if !prompts.is_empty() => vec![Message::system(prompts)],
        Ok(_) => Vec::new(),
        Err(error) => {
            tracing::warn!(%error, "读取长期记忆失败，本次请求不注入记忆");
            Vec::new()
        }
    }
}

fn final_answer(id: String, content: &str) -> Result<AgentOutput, AgentError> {
    let answer = content.trim();
    if answer.is_empty() {
        return Err(AgentError::other("模型没有返回内容"));
    }

    Ok(AgentOutput::text(id, answer))
}

pub(crate) async fn execute_tool(
    converation_id: impl Into<String>,
    tools: &ToolBox,
    req: ToolCallRequest,
) -> Result<ToolResponse, AgentError> {
    let span = ToolCallSpan::make_span(converation_id.into());
    let resp = match &req {
        ToolCallRequest::Function(call) => {
            span.record_tool_name(&call.name);
            let tool = tools.get(&call.name).inspect_err(|e| span.record_err(e))?;
            tool.run(call.arguments.clone())
                .await
                .inspect(|result| span.record_tool_result(&result.content))
                .inspect_err(|e| span.record_err(e))?
        }
        ToolCallRequest::Custom(_call) => {
            span.record_err("不支持的命令");
            return Err(AgentError::other("不支持的命令"));
        }
    };

    Ok(resp)
}

pub(crate) fn truncate(text: &str, max_chars: usize) -> Cow<'_, str> {
    match text.char_indices().nth(max_chars) {
        None => Cow::Borrowed(text),
        Some((index, _)) => Cow::Owned(format!("{}...", &text[..index])),
    }
}
