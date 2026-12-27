// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use std::sync::Arc;

use async_trait::async_trait;
use std::collections::HashMap;

use super::Document;
use super::RagError;
use super::Retriever;

use crate::rag::store::{SparseStore, SparseTerm};
use crate::rag::tokenizer::Tokenizer;

pub struct SparseRetriever {
    tokenizer: Arc<dyn Tokenizer>,
    index: Arc<dyn SparseStore>,
}

impl SparseRetriever {
    pub fn new(tokenizer: Arc<dyn Tokenizer>, index: Arc<dyn SparseStore>) -> Self {
        Self { tokenizer, index }
    }
}

#[async_trait]
impl Retriever for SparseRetriever {
    async fn retrieve(&self, query: &str, top_k: usize) -> Result<Vec<Document>, RagError> {
        let mut terms = self.tokenizer.tokenize(query);
        terms.sort();
        terms.dedup();

        let mut merged: HashMap<String, Document> = HashMap::new();
        for term in terms {
            let query = SparseTerm { term, tf: 1 };
            for document in self.index.search(&query, top_k).await? {
                merged
                    .entry(document.id.clone())
                    .and_modify(|existing| existing.score += document.score)
                    .or_insert(document);
            }
        }

        let mut documents: Vec<Document> = merged.into_values().collect();
        documents.sort_by(|left, right| right.score.total_cmp(&left.score));
        documents.truncate(top_k);
        Ok(documents)
    }
}
