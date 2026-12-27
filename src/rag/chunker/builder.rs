// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use std::sync::Arc;

use crate::rag::RagError;

use super::Chunker;
use super::fixed::FixedSizedChunker;

// 切割类型
#[derive(Clone, Copy)]
pub enum ChunkKind {
    FixedChunk,
}

// ChunkBuilder[#TODO] (shoule add some comments )
pub struct ChunkBuilder {
    chunk_kind: ChunkKind,
    chunk_size: usize,
    chunk_overlap: usize,
}

impl Default for ChunkBuilder {
    fn default() -> Self {
        Self {
            chunk_kind: ChunkKind::FixedChunk,
            chunk_size: 512,
            chunk_overlap: 20,
        }
    }
}

impl ChunkBuilder {
    pub fn build(self) -> Result<Arc<dyn Chunker>, RagError> {
        match self.chunk_kind {
            ChunkKind::FixedChunk => Ok(Arc::new(FixedSizedChunker::new(
                self.chunk_size,
                self.chunk_overlap,
            ))),
        }
    }
    pub fn with_chunk_size(mut self, chunk_size: usize) -> Self {
        self.chunk_size = chunk_size;
        self
    }
    pub fn with_overlap(mut self, chunk_overlap: usize) -> Self {
        self.chunk_overlap = chunk_overlap;
        self
    }
    pub fn with_chunk_typ(mut self, chunk_typ: ChunkKind) -> Self {
        self.chunk_kind = chunk_typ;
        self
    }
}
