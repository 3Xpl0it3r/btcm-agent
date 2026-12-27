// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use std::fs;
use std::io;
use std::path::PathBuf;

use crate::context::Message;

use super::error::SessionError;

pub struct Session {
    path: Option<PathBuf>,
}

impl Session {
    pub(crate) fn open(session_id: &str, session_path: Option<PathBuf>) -> io::Result<Self> {
        let path = match session_path {
            Some(dir) => {
                fs::create_dir_all(&dir)?;
                Some(dir.join(format!("{session_id}.json")))
            }
            None => None,
        };
        Ok(Self { path })
    }

    // 从磁盘加载session
    pub fn load(&self) -> Result<Vec<Message>, SessionError> {
        let Some(path) = &self.path else {
            return Ok(Vec::new());
        };

        match fs::read_to_string(path) {
            Ok(ref text) => Ok(serde_json::from_str(text)?),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
            Err(error) => Err(error.into()),
        }
    }

    // 同步到文件
    pub fn persistent(&self, messages: &[Message]) -> Result<(), SessionError> {
        let Some(path) = &self.path else {
            return Ok(());
        };

        let json = serde_json::to_string_pretty(messages)?;
        let tmp = path.with_extension("json.tmp");
        if let Err(error) = fs::write(&tmp, json).and_then(|()| fs::rename(&tmp, path)) {
            let _ = fs::remove_file(&tmp);
            return Err(error.into());
        }
        Ok(())
    }

    // 删除session
    pub fn clear(&self) {
        let Some(path) = &self.path else {
            return;
        };
        if let Err(error) = fs::remove_file(path)
            && error.kind() != io::ErrorKind::NotFound
        {
            tracing::warn!(%error, path = %path.display(), "删除 session 文件失败");
        }
    }
}
