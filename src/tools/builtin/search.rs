// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use std::collections::HashMap;

use async_trait::async_trait;
use schemars::{JsonSchema, schema_for};
use serde::{Deserialize, Serialize};
use serpapi::serpapi::Client;

use crate::tools::error::ToolError;
use crate::tools::{Tool, ToolResponse, ToolSpec};

const TOOL_DESCRIPTION: &str =
    "一个网页搜索引擎。当你需要回答关于时事、事实以及在你的知识库中找不到的信息时，应使用此工具。";

// 密钥只从环境变量读取。
const SERPAPI_API_KEY_ENV: &str = "SERPAPI_API_KEY";

const SEARCH_ENGINE: &str = "google";
const SEARCH_LANGUAGE: &str = "zh-cn";
const SEARCH_REGION: &str = "cn";
const SEARCH_GOOGLE_DOMAIN: &str = "google.com";

#[derive(JsonSchema, Serialize, Deserialize)]
pub struct SearchParams {
    query: String,
}

// SearchTool[#TODO] (shoule add some comments )
pub struct SearchTool {
    api_key: String,
}

impl SearchTool {
    pub fn new(api_key: impl Into<String>) -> Self {
        Self {
            api_key: api_key.into(),
        }
    }

    pub fn from_env() -> Result<Self, ToolError> {
        let api_key = std::env::var(SERPAPI_API_KEY_ENV)
            .map_err(|_| ToolError::other(format!("未配置环境变量 {SERPAPI_API_KEY_ENV}")))?;

        Ok(Self::new(api_key))
    }
}

impl SearchTool {
    fn parse_query(raw: &str) -> Result<String, ToolError> {
        let raw = raw.trim();

        if raw.is_empty() {
            return Err(ToolError::other("搜索关键词不能为空".to_string()));
        }

        if raw.starts_with('{') {
            // 只解析第一个 JSON 值，容忍模型在参数后面多写的内容。
            let mut deserializer = serde_json::Deserializer::from_str(raw);
            let params = SearchParams::deserialize(&mut deserializer)?;
            let query = params.query.trim();

            if query.is_empty() {
                return Err(ToolError::other("搜索关键词不能为空".to_string()));
            }

            return Ok(query.to_string());
        }

        Ok(raw.to_string())
    }
}

#[async_trait]
impl Tool for SearchTool {
    async fn run(&self, parameters: String) -> Result<ToolResponse, ToolError> {
        let query = Self::parse_query(&parameters)?;

        let mut setting = HashMap::new();
        setting.insert("api_key".to_string(), self.api_key.clone());
        setting.insert("engine".to_string(), SEARCH_ENGINE.to_string());

        let client = Client::new(setting)
            .map_err(|e| ToolError::other(format!("初始化 SerpApi 客户端失败: {e}")))?;

        let mut parameter = HashMap::<String, String>::new();
        parameter.insert("q".to_string(), query);
        parameter.insert("hl".to_string(), SEARCH_LANGUAGE.to_string());
        parameter.insert("gl".to_string(), SEARCH_REGION.to_string());
        parameter.insert(
            "google_domain".to_string(),
            SEARCH_GOOGLE_DOMAIN.to_string(),
        );

        let markdown = client
            .md(parameter)
            .await
            .map_err(|e| ToolError::other(format!("SerpApi 搜索失败: {e}")))?;

        if markdown.trim().is_empty() {
            return Err(ToolError::other("SerpApi 返回了空结果".to_string()));
        }

        Ok(ToolResponse::new(markdown))
    }

    fn spec(&self) -> ToolSpec {
        ToolSpec::new("search", TOOL_DESCRIPTION, schema_for!(SearchParams))
    }
}
