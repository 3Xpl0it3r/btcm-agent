// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use std::sync::Arc;

use async_trait::async_trait;

use super::Embedder;
use crate::rag::error::RagError;
use crate::rag::tokenizer::{JiebaTokenizer, Tokenizer};

pub struct HashEmbedder {
    dimensions: usize,
    tokenizer: Arc<dyn Tokenizer>,
}

impl HashEmbedder {
    pub fn new(dimensions: usize) -> Self {
        Self {
            dimensions: dimensions.max(1),
            tokenizer: Arc::new(JiebaTokenizer),
        }
    }
}

#[async_trait]
impl Embedder for HashEmbedder {
    async fn embed(&self, texts: &[String]) -> Result<Vec<Vec<f32>>, RagError> {
        Ok(texts
            .iter()
            .map(|text| {
                let mut vector = vec![0.0; self.dimensions];
                for word in self.tokenizer.tokenize(text) {
                    let mut hash = 1469598103934665603u64;
                    for byte in word.bytes() {
                        hash ^= byte as u64;
                        hash = hash.wrapping_mul(1099511628211);
                    }
                    vector[hash as usize % self.dimensions] += 1.0;
                }
                normalize(vector)
            })
            .collect())
    }
}

fn normalize(mut vector: Vec<f32>) -> Vec<f32> {
    let norm = vector.iter().map(|value| value * value).sum::<f32>().sqrt();
    if norm > 0.0 {
        for value in &mut vector {
            *value /= norm;
        }
    }
    vector
}
