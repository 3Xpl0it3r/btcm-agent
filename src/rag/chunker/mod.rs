// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

mod builder;
mod chunker;
mod fixed;

use super::document::Document;

pub use builder::{ChunkBuilder, ChunkKind};
pub use chunker::Chunker;
