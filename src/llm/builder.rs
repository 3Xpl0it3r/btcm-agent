// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use std::sync::Arc;

use super::config::ModelProviderConfig;
use super::model::Model;
use super::providers::OpenAiCompatibleProvider;

pub struct LlmBuilder {
    config: ModelProviderConfig,
}

impl LlmBuilder {
    pub fn build(self) -> Arc<dyn Model> {
        let config = self.config;
        Arc::new(OpenAiCompatibleProvider::new(
            config.api_key,
            config.api_base,
            config.model_id,
        ))
    }

    pub fn with_config(mut self, base_config: ModelProviderConfig) -> Self {
        self.config = base_config;
        self
    }
}

impl Default for LlmBuilder {
    fn default() -> Self {
        Self {
            config: Default::default(),
        }
    }
}
