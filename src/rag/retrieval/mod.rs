// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

mod dense;
mod hybrid;
mod retriever;
mod sparse;

use super::document::Document;
use super::error::RagError;

pub use dense::DenseRetriever;
pub use hybrid::HybridRetriever;
pub use retriever::Retriever;
pub use sparse::SparseRetriever;
