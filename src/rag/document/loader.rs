// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use async_trait::async_trait;

use super::Document;
use crate::rag::error::RagError;

#[async_trait]
pub trait DocumentLoader: Send + Sync {
    async fn load(&self) -> Result<Vec<Document>, RagError>;
}
