use std::path::PathBuf;

use async_trait::async_trait;

use crate::rag::error::RagError;

use super::{Document, DocumentLoader};

pub struct TextFileLoader {
    paths: Vec<PathBuf>,
}

impl TextFileLoader {
    pub fn new(paths: impl IntoIterator<Item = impl Into<PathBuf>>) -> Self {
        Self {
            paths: paths.into_iter().map(Into::into).collect(),
        }
    }
}

#[async_trait]
impl DocumentLoader for TextFileLoader {
    async fn load(&self) -> Result<Vec<Document>, RagError> {
        let mut documents: Vec<Document> = Vec::with_capacity(self.paths.len());
        for path in &self.paths {
            let abs_path = tokio::fs::canonicalize(path)
                .await
                .map_err(|e| RagError::other(e.to_string()))?;
            let text = tokio::fs::read_to_string(&abs_path)
                .await
                .map_err(|e| RagError::other(e.to_string()))?;
            documents.push(Document::new(abs_path.to_string_lossy(), text));
        }

        Ok(documents)
    }
}
