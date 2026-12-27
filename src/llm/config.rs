// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

// 大模型通用的配置
#[derive(Clone, Default)]
pub struct ModelProviderConfig {
    // apikey
    pub api_key: String,
    // 大模型baseurl
    pub api_base: String,
    // 具体模型
    pub model_id: String,
}
