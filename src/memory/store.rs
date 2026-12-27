// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use super::error::MemoryError;
use super::template::render;
use super::types::MemoryEntry;

pub struct MemoryStore {
    path: PathBuf,
    entries: Mutex<Vec<MemoryEntry>>,
}

impl MemoryStore {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, MemoryError> {
        let path = path.as_ref().to_path_buf();
        let entries = match fs::read_to_string(&path) {
            Ok(text) if text.trim().is_empty() => Vec::new(),
            Ok(text) => serde_json::from_str(&text)
                .map_err(|error| MemoryError::other(format!("解析记忆文件失败: {error}")))?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            Err(error) => {
                return Err(MemoryError::other(format!("读取记忆文件失败: {error}")));
            }
        };
        Ok(Self {
            path,
            entries: Mutex::new(entries),
        })
    }

    pub fn add(&self, memory: MemoryEntry) -> Result<(), MemoryError> {
        let mut guard = self
            .entries
            .lock()
            .map_err(|_| MemoryError::other("获取记忆锁失败"))?;
        guard.push(memory);
        self.persist(&guard)?;
        Ok(())
    }

    pub fn search(&self, limit: Option<usize>) -> Result<Vec<MemoryEntry>, MemoryError> {
        let entries = self
            .entries
            .lock()
            .map_err(|_| MemoryError::other("获取记忆锁失败"))?;
        match limit {
            Some(limit) => Ok(entries.iter().take(limit).cloned().collect()),
            None => Ok(entries.clone()),
        }
    }

    pub fn prompts(&self) -> Result<String, MemoryError> {
        let entries = self
            .entries
            .lock()
            .map_err(|_| MemoryError::other("获取记忆锁失败"))?
            .clone();
        Ok(render(entries))
    }

    fn persist(&self, entries: &[MemoryEntry]) -> Result<(), MemoryError> {
        if let Some(parent) = self.path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)
                .map_err(|error| MemoryError::other(format!("创建记忆目录失败: {error}")))?;
        }
        let json = serde_json::to_string_pretty(entries)
            .map_err(|error| MemoryError::other(format!("序列化记忆失败: {error}")))?;
        fs::write(&self.path, json)
            .map_err(|error| MemoryError::other(format!("写入记忆文件失败: {error}")))
    }
}
