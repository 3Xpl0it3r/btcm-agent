// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use crate::rag::document::Document;

pub trait Chunker: Send + Sync {
    fn chunk(&self, document: &Document) -> Vec<Document>;
}
