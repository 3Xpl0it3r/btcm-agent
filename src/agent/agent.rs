// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use std::path::PathBuf;
use std::sync::Arc;

use schemars::JsonSchema;
use serde::{Serialize, de::DeserializeOwned};

use crate::context::Message;
use crate::llm::LlmBuilder;
use crate::memory::MemoryStore;
use crate::session::Session;
use crate::tools::{Tool, ToolBox};
use crate::utils::random_id;

use super::base::BaseAgent;
use super::config::AgentConfig;
use super::error::AgentError;
use super::output_tool::OutputTool;
use super::{AgentInput, AgentOutput, AgentStream, RunContext};

const DEFAULT_SYSTEM_PROMPT: &str = "你是一个能够调用工具的智能助手.用中文回答";

pub struct Agent {
    base_agent: BaseAgent,
    session: Arc<Session>,
    // 充当sessionid的同时也充当conveesation, 后面是否拆分再说
    session_id: String,
    session_path: Option<PathBuf>,
    current_model: String,
}

impl Agent {
    pub fn new(config: AgentConfig) -> Result<Self, AgentError> {
        let session_id = random_id("session");
        let session = Session::open(&session_id, config.session_path.clone())?;
        let current_model = config.model_id.clone();
        let llm = LlmBuilder::default().with_config((&config).into()).build();
        let mut base_agent = BaseAgent::new(random_id("agent"), llm, DEFAULT_SYSTEM_PROMPT);

        let toolbox = ToolBox::with_builtin();
        base_agent.toolbox = Arc::new(toolbox);

        Ok(Self {
            current_model,
            base_agent,
            session: Arc::new(session),
            session_id,
            session_path: config.session_path,
        })
    }

    pub async fn run(&self, input: AgentInput) -> Result<AgentOutput, AgentError> {
        let ctx = RunContext::new(self.session.clone());
        self.base_agent
            .run(&ctx, Message::user(input.content))
            .await
    }

    pub async fn run_stream(&self, input: AgentInput) -> AgentStream<'_> {
        let ctx = RunContext::new(self.session.clone());
        self.base_agent
            .run_stream(&ctx, Message::user(input.content))
    }

    pub fn toolbox(mut self, toolbox: ToolBox) -> Result<Self, AgentError> {
        self.base_agent.toolbox = Arc::new(toolbox);
        Ok(self)
    }
    // 指定sessionid
    pub fn with_session_id(mut self, session_id: impl Into<String>) -> Result<Self, AgentError> {
        let session_id = session_id.into();
        if session_id.is_empty() {
            return Err(AgentError::other("session_id 不能为空"));
        }
        let session = Session::open(&session_id, self.session_path.clone())?;
        self.session = Arc::new(session);
        self.session_id = session_id;
        Ok(self)
    }

    // 配置结构化输出的工具
    pub fn output_type<T>(mut self) -> Result<Self, AgentError>
    where
        T: JsonSchema + Serialize + DeserializeOwned + 'static,
    {
        let tool: Arc<dyn Tool> = Arc::new(OutputTool::<T>::new());
        Arc::make_mut(&mut self.base_agent.toolbox).add_shared(tool)?;
        Ok(self)
    }

    pub fn system_prompt(mut self, prompt: impl Into<String>) -> Self {
        self.base_agent.system_prompt = prompt.into();
        self
    }

    pub fn max_steps(mut self, max_steps: u32) -> Self {
        self.base_agent.max_steps = max_steps;
        self
    }

    pub fn max_tool_result_chars(mut self, max_chars: usize) -> Self {
        self.base_agent.max_tool_result_chars = max_chars;
        self
    }

    pub fn memory(mut self, store: Arc<MemoryStore>) -> Self {
        self.base_agent.memory = Some(store);
        self
    }

    pub fn session_id(&self) -> &str {
        self.session_id.as_str()
    }

    pub fn model_id(&self) -> &str {
        self.current_model.as_str()
    }
}
