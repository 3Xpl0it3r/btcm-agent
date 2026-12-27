// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use std::sync::LazyLock;

use jieba_rs::Jieba;

use super::Tokenizer;
use super::utils::clean_token;

static JIEBA: LazyLock<Jieba> = LazyLock::new(Jieba::new);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct JiebaTokenizer;

impl JiebaTokenizer {
    pub fn new() -> Self {
        Self
    }
}

impl Tokenizer for JiebaTokenizer {
    fn tokenize(&self, text: &str) -> Vec<String> {
        JIEBA
            .cut_for_search(text, true)
            .into_iter()
            .filter_map(|token| clean_token(token.word))
            .collect()
    }
}
