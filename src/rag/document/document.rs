// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Document {
    pub id: String,
    pub text: String,
    pub score: f32,
}

impl Document {
    pub fn new(id: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            score: 0.0,
        }
    }
}
