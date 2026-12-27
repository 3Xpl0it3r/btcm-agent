use super::Chunker;
use super::Document;

pub(super) struct FixedSizedChunker {
    chunk_size: usize,
    chunk_overlap: usize,
}

impl FixedSizedChunker {
    pub fn new(chunk_size: usize, chunk_overlap: usize) -> Self {
        Self {
            chunk_size: chunk_size.max(1),
            chunk_overlap,
        }
    }
}

impl Chunker for FixedSizedChunker {
    fn chunk(&self, document: &Document) -> Vec<Document> {
        let chars: Vec<char> = document.text.chars().collect();
        let mut chunks = Vec::new();
        let mut start = 0;
        while start < chars.len() {
            let end = (start + self.chunk_size).min(chars.len());
            chunks.push(Document::new(
                format!("{}#{}", document.id, chunks.len()),
                chars[start..end].iter().collect::<String>(),
            ));
            if end == chars.len() {
                break;
            }
            start = end.saturating_sub(self.chunk_overlap.min(self.chunk_size.saturating_sub(1)));
        }

        chunks
    }
}
