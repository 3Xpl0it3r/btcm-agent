// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use async_trait::async_trait;

use crate::rag::error::RagError;

#[async_trait]
pub trait Embedder: Send + Sync {
    async fn embed(&self, texts: &[String]) -> Result<Vec<Vec<f32>>, RagError>;
}
