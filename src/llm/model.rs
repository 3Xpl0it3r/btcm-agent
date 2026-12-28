// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use super::error::LlmError;
use super::types::{InvokeModelRequest, ModelResponse, ModelStreamResponse};

#[async_trait::async_trait]
pub trait Model: Sync + Send {
    async fn invoke(&self, request: InvokeModelRequest) -> Result<ModelResponse, LlmError>;
    async fn invoke_streamable(
        &self,
        request: InvokeModelRequest,
    ) -> Result<ModelStreamResponse, LlmError>;

    fn provider(&self) -> &str;
    fn model_id(&self) -> &str;
}
