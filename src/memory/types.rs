// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MemoryEntry {
    pub id: String,
    pub content: String,
    pub created_at: i64,
    pub updated_at: i64,
    pub ttl_ms: Option<u64>,
}
