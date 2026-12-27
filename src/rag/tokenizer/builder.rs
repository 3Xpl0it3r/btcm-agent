// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use std::sync::Arc;

use crate::rag::RagError;

use super::{Tokenizer, jieba, whitespace};

#[derive(Clone, Copy)]
pub enum TokenizerKind {
    Jieba,
    Whitespace,
}

// TokenizerBuilder[#TODO] (shoule add some comments )
pub struct TokenizerBuilder {
    kind: TokenizerKind,
}

impl Default for TokenizerBuilder {
    fn default() -> Self {
        Self {
            kind: TokenizerKind::Whitespace,
        }
    }
}

impl TokenizerBuilder {
    pub fn build(self) -> Result<Arc<dyn Tokenizer>, RagError> {
        match self.kind {
            TokenizerKind::Jieba => Ok(Arc::new(jieba::JiebaTokenizer::default())),
            TokenizerKind::Whitespace => Ok(Arc::new(whitespace::WhitespaceTokenizer::default())),
        }
    }

    pub fn with_kind(mut self, kind: TokenizerKind) -> Self {
        self.kind = kind;
        self
    }
}
