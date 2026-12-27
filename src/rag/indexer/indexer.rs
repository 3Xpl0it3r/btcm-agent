// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use async_trait::async_trait;

use crate::rag::document::Document;
use crate::rag::error::RagError;

#[async_trait]
pub trait Indexer: Send + Sync {
    async fn add(&self, documents: Vec<Document>) -> Result<(), RagError>;

    async fn delete_by_id_prefix(&self, prefix: &str) -> Result<usize, RagError>;
}
