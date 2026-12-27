// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use async_trait::async_trait;

use super::Reranker;
use crate::rag::document::Document;
use crate::rag::error::RagError;

#[derive(Debug, Clone, Copy, Default)]
pub struct NoOpReranker;

#[async_trait]
impl Reranker for NoOpReranker {
    async fn rerank(
        &self,
        _query: &str,
        results: Vec<Document>,
    ) -> Result<Vec<Document>, RagError> {
        Ok(results)
    }
}
