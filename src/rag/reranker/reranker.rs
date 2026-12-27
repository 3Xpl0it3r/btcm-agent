// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use async_trait::async_trait;

use crate::rag::document::Document;
use crate::rag::error::RagError;

#[async_trait]
pub trait Reranker: Send + Sync {
    async fn rerank(&self, query: &str, results: Vec<Document>) -> Result<Vec<Document>, RagError>;
}
