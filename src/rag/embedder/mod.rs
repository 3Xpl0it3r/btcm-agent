// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

mod embedder;
mod hash;
mod similarity;

pub use embedder::Embedder;
pub(super) use similarity::cosine_similarity;
