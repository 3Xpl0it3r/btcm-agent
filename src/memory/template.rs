// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use minijinja::render;

use super::types::MemoryEntry;

const MEMORY_TEMPLATE: &str = r#"===== 长期记忆 =====

【相关记忆】
{% for memory in memories %}- {{ memory }}{% if not loop.last %}
{% endif %}{% endfor %}"#;

pub(super) fn render(entries: Vec<MemoryEntry>) -> String {
    if entries.is_empty() {
        return String::new();
    }

    let memories: Vec<&str> = entries.iter().map(|entry| entry.content.as_str()).collect();
    render!(
        MEMORY_TEMPLATE,
        memories => memories,
    )
}
