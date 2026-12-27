// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.
//
/// MemoryTool 是把Meory 当做工具来让大模型调用,封装了Memory
use std::sync::Arc;

use async_trait::async_trait;
use schemars::{JsonSchema, schema_for};
use serde::Deserialize;

use crate::tools::error::ToolError;
use crate::tools::{Tool, ToolResponse, ToolSpec};

use super::MemoryStore;
use super::types::MemoryEntry;

const TOOL_NAME: &str = "search_memory";
const TOOL_DESCRIPTION: &str = "查询长期记忆。此工具不接收查询词，按存储顺序返回记忆内容。可以用可选参数 limit 限制返回条数，不传则返回全部记忆。";

#[derive(Default, Deserialize, JsonSchema)]
struct SearchMemoryParams {
    limit: Option<usize>,
}

pub(crate) struct MemoryTool {
    store: Arc<MemoryStore>,
}

impl MemoryTool {
    pub(crate) fn new(store: Arc<MemoryStore>) -> Self {
        Self { store }
    }

    fn parse_params(parameters: &str) -> Result<SearchMemoryParams, ToolError> {
        if parameters.trim().is_empty() {
            return Ok(SearchMemoryParams::default());
        }
        Ok(serde_json::from_str(parameters)?)
    }
}

fn format_entries(entries: &[MemoryEntry]) -> String {
    entries
        .iter()
        .map(|entry| format!("- {}", entry.content))
        .collect::<Vec<_>>()
        .join("\n")
}

#[async_trait]
impl Tool for MemoryTool {
    async fn run(&self, parameters: String) -> Result<ToolResponse, ToolError> {
        let params = Self::parse_params(&parameters)?;
        let entries = self
            .store
            .search(params.limit)
            .map_err(|error| ToolError::other(error.to_string()))?;
        Ok(ToolResponse::new(format_entries(&entries)))
    }

    fn spec(&self) -> ToolSpec {
        ToolSpec::new(TOOL_NAME, TOOL_DESCRIPTION, schema_for!(SearchMemoryParams))
    }
}
