// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

pub trait Tokenizer: Send + Sync {
    fn tokenize(&self, text: &str) -> Vec<String>;
}
