// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

pub(super) fn clean_token(word: &str) -> Option<String> {
    let word = word.trim().to_lowercase();
    if word.is_empty() || !word.chars().any(|character| character.is_alphanumeric()) {
        return None;
    }
    Some(word)
}
