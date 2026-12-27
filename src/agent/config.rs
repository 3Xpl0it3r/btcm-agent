// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use std::path::PathBuf;

use crate::llm::config::ModelProviderConfig;

use super::error::AgentError;

const DEFAULT_SESSION_PATH: &str = "store/session";

#[derive(Clone)]
pub struct AgentConfig {
    pub(super) api_key: String,
    pub(super) api_base: String,
    pub(super) model_id: String,
    pub(super) session_path: Option<PathBuf>,
}

impl AgentConfig {
    pub fn from_env() -> Result<Self, AgentError> {
        let api_key =
            std::env::var("API_KEY").map_err(|_| AgentError::other("环境变量不存在:API_KEY"))?;
        let api_base =
            std::env::var("BASE_URL").map_err(|_| AgentError::other("环境变量不存在:BASE_URL"))?;
        let model_id =
            std::env::var("MODEL_ID").map_err(|_| AgentError::other("环境变量不存在:MODEL_ID"))?;

        Ok(Self {
            api_key,
            api_base,
            model_id,
            session_path: Some(PathBuf::from(DEFAULT_SESSION_PATH)),
        })
    }

    pub fn model_id(&self) -> &str {
        &self.model_id
    }

    // 关闭 session 持久化
    pub fn without_session_store(mut self) -> Self {
        self.session_path = None;
        self
    }
}

// AgentConfig  ->  ModelProcierConfig
impl From<&AgentConfig> for ModelProviderConfig {
    fn from(config: &AgentConfig) -> Self {
        ModelProviderConfig {
            api_key: config.api_key.clone(),
            api_base: config.api_base.clone(),
            model_id: config.model_id.clone(),
        }
    }
}
