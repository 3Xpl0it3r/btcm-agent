// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use schemars::{JsonSchema, schema_for};
use serde::Deserialize;

use crate::context::Message;
use crate::llm::LlmBuilder;
use crate::tools::error::ToolError;
use crate::tools::{Tool, ToolResponse, ToolSpec};

use super::base::BaseAgent;
use super::config::AgentConfig;
use super::context::RunContext;
use super::types::AgentInput;

#[derive(JsonSchema, Deserialize)]
struct SubAgentInput {
    context: String,
}

pub struct SubAgentTool {
    agent: BaseAgent,
    name: String,
    description: String,
}

impl SubAgentTool {
    pub fn new(
        name: impl Into<String>,
        config: AgentConfig,
        description: impl Into<String>,
        system_propmts: impl Into<String>,
    ) -> Self {
        let name: String = name.into();
        let llm = LlmBuilder::default().with_config((&config).into()).build();
        Self {
            agent: BaseAgent::new(&name, llm, system_propmts.into()),
            name,
            description: description.into(),
        }
    }
}

#[async_trait::async_trait]
impl Tool for SubAgentTool {
    async fn run(&self, parameters: String) -> Result<ToolResponse, ToolError> {
        let input: SubAgentInput = serde_json::from_str(&parameters)?;

        let output = self
            .agent
            .run(&RunContext::anonymous(), Message::user(input.context))
            .await
            .map_err(|err| ToolError::other(err.to_string()))?;

        Ok(ToolResponse::new(output.content()))
    }

    fn spec(&self) -> ToolSpec {
        ToolSpec::new(
            self.name.clone(),
            self.description.clone(),
            schema_for!(SubAgentInput),
        )
    }
}
