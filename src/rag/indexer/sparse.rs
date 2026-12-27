// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;

use crate::rag::document::Document;
use crate::rag::error::RagError;
use crate::rag::store::{SparseEntry, SparseStore, SparseTerm};
use crate::rag::tokenizer::Tokenizer;

use super::Indexer;

pub struct SparseIndexer {
    index: Arc<dyn SparseStore>,
    tokenizer: Arc<dyn Tokenizer>,
}

impl SparseIndexer {
    pub fn new(store: Arc<dyn SparseStore>, tokenizer: Arc<dyn Tokenizer>) -> Self {
        Self {
            index: store,
            tokenizer,
        }
    }

    fn analyze(&self, text: &str) -> (u32, Vec<SparseTerm>) {
        let tokens = self.tokenizer.tokenize(text);
        let n_tokens = tokens.len() as u32;

        let mut counts: HashMap<String, u32> = HashMap::new();
        for term in tokens {
            *counts.entry(term).or_insert(0) += 1;
        }
        let terms = counts
            .into_iter()
            .map(|(term, tf)| SparseTerm { term, tf })
            .collect();

        (n_tokens, terms)
    }
}

#[async_trait]
impl Indexer for SparseIndexer {
    async fn add(&self, documents: Vec<Document>) -> Result<(), RagError> {
        let entries = documents
            .into_iter()
            .map(|document| {
                let (n_tokens, terms) = self.analyze(&document.text);
                SparseEntry {
                    id: document.id,
                    text: document.text,
                    n_tokens,
                    terms,
                }
            })
            .collect();
        self.index.upsert(entries).await
    }

    async fn delete_by_id_prefix(&self, prefix: &str) -> Result<usize, RagError> {
        self.index.delete_by_id_prefix(prefix).await
    }
}
