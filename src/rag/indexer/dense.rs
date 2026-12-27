// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use std::sync::Arc;

use async_trait::async_trait;

use super::Indexer;
use crate::rag::document::Document;
use crate::rag::embedder::Embedder;
use crate::rag::error::RagError;
use crate::rag::store::{VectorEntry, VectorStore};

pub struct DenseIndexer {
    embedder: Arc<dyn Embedder>,
    store: Arc<dyn VectorStore>,
}

impl DenseIndexer {
    pub fn new(embedder: Arc<dyn Embedder>, store: Arc<dyn VectorStore>) -> Self {
        Self { embedder, store }
    }
}

#[async_trait]
impl Indexer for DenseIndexer {
    async fn add(&self, documents: Vec<Document>) -> Result<(), RagError> {
        let texts: Vec<String> = documents
            .iter()
            .map(|document| document.text.clone())
            .collect();
        let embeddings = self.embedder.embed(&texts).await?;
        if embeddings.len() != documents.len() {
            return Err(RagError::other(format!(
                "embedder 返回 {} 个向量，期望 {} 个",
                embeddings.len(),
                documents.len()
            )));
        }

        let entries = documents
            .into_iter()
            .zip(embeddings)
            .map(|(document, vector)| VectorEntry {
                id: document.id,
                text: document.text,
                vector,
            })
            .collect();
        self.store.upsert(entries).await
    }

    async fn delete_by_id_prefix(&self, prefix: &str) -> Result<usize, RagError> {
        self.store.delete_by_id_prefix(prefix).await
    }
}
