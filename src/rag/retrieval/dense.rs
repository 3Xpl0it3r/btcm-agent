// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use std::sync::Arc;

use async_trait::async_trait;

use super::Retriever;
use crate::rag::document::Document;
use crate::rag::embedder::Embedder;
use crate::rag::error::RagError;
use crate::rag::store::VectorStore;

pub struct DenseRetriever {
    embedder: Arc<dyn Embedder>,
    store: Arc<dyn VectorStore>,
}

impl DenseRetriever {
    pub fn new(embedder: Arc<dyn Embedder>, store: Arc<dyn VectorStore>) -> Self {
        Self { embedder, store }
    }
}

#[async_trait]
impl Retriever for DenseRetriever {
    async fn retrieve(&self, query: &str, top_k: usize) -> Result<Vec<Document>, RagError> {
        let mut vectors = self.embedder.embed(&[query.to_string()]).await?;
        let embedding = vectors
            .pop()
            .ok_or_else(|| RagError::other("embedder 未返回查询向量".to_string()))?;
        self.store.search(&embedding, top_k).await
    }
}
