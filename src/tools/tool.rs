// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use super::error::ToolError;
use super::types::{ToolResponse, ToolSpec};

#[async_trait::async_trait]
pub trait Tool: Send + Sync {
    async fn run(&self, parameters: String) -> Result<ToolResponse, ToolError>;
    fn spec(&self) -> ToolSpec;
}
