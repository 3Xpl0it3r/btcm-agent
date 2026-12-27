// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use std::cmp::Ordering;
use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;

use super::Document;
use super::RagError;
use super::Retriever;

pub const DEFAULT_RRF_K: f32 = 60.0;

pub struct HybridRetriever {
    routes: Vec<Arc<dyn Retriever>>,
    rrf_k: f32,
}

impl HybridRetriever {
    pub fn new(routes: Vec<Arc<dyn Retriever>>) -> Self {
        Self {
            routes,
            rrf_k: DEFAULT_RRF_K,
        }
    }

    pub fn with_rrf_k(mut self, rrf_k: f32) -> Self {
        self.rrf_k = rrf_k.max(0.0);
        self
    }

    pub fn routes(&self) -> &[Arc<dyn Retriever>] {
        &self.routes
    }
}

#[async_trait]
impl Retriever for HybridRetriever {
    async fn retrieve(&self, query: &str, top_k: usize) -> Result<Vec<Document>, RagError> {
        match self.routes.as_slice() {
            [] => Ok(Vec::new()),
            [only] => only.retrieve(query, top_k).await,
            routes => {
                let mut lists = Vec::with_capacity(routes.len());
                for route in routes {
                    lists.push(route.retrieve(query, top_k).await?);
                }
                Ok(fuse(lists, self.rrf_k, top_k))
            }
        }
    }
}

fn fuse(lists: Vec<Vec<Document>>, rrf_k: f32, top_k: usize) -> Vec<Document> {
    let mut fused: HashMap<String, (Document, f32)> = HashMap::new();
    for list in lists {
        for (rank, document) in list.into_iter().enumerate() {
            let contribution = 1.0 / (rrf_k + rank as f32 + 1.0);
            match fused.get_mut(&document.id) {
                Some((_, score)) => *score += contribution,
                None => {
                    let id = document.id.clone();
                    fused.insert(id, (document, contribution));
                }
            }
        }
    }

    let mut scored: Vec<(Document, f32)> = fused.into_values().collect();
    scored.sort_by(|left, right| right.1.partial_cmp(&left.1).unwrap_or(Ordering::Equal));
    scored.truncate(top_k.max(1));
    scored
        .into_iter()
        .map(|(mut document, score)| {
            document.score = score;
            document
        })
        .collect()
}
