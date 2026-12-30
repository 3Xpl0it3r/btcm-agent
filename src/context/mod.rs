// 上下文工程，参考文档
// https://bojieli.github.io/ai-agent-book/astro/book/chapter2/
mod message;

pub mod format;
pub use message::{Message, MessageContent, MessageRole};
