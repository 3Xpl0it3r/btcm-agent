// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use std::marker::PhantomData;

use async_trait::async_trait;
use schemars::{JsonSchema, schema_for};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;

use crate::tools::error::ToolError;
use crate::tools::{Tool, ToolResponse, ToolSpec};

// 写死的tool名称，不允许其他工具也叫这个名字
pub const OUTPUT_TOOL_NAME: &str = "final_output_format";
const OUTPUT_TOOL_DESCRIPTION: &str = "提交最终答案并结束任务，参数必须符合给定的 JSON Schema。";

pub struct OutputTool<T> {
    schema: Value,
    _marker: PhantomData<fn() -> T>,
}

impl<T> Clone for OutputTool<T> {
    fn clone(&self) -> Self {
        Self {
            schema: self.schema.clone(),
            _marker: PhantomData,
        }
    }
}

impl<T> OutputTool<T>
where
    T: JsonSchema + Serialize + DeserializeOwned + 'static,
{
    pub fn new() -> Self {
        let schema = serde_json::to_value(schema_for!(T))
            .unwrap_or_else(|_| serde_json::json!({"type": "object"}));
        Self {
            schema,
            _marker: PhantomData,
        }
    }
}

impl<T> Default for OutputTool<T>
where
    T: JsonSchema + Serialize + DeserializeOwned + 'static,
{
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl<T> Tool for OutputTool<T>
where
    T: JsonSchema + Serialize + DeserializeOwned + 'static,
{
    async fn run(&self, parameters: String) -> Result<ToolResponse, ToolError> {
        let value: T = serde_json::from_str(&parameters)?;
        let value = serde_json::to_value(value)?;
        Ok(ToolResponse::new(value.to_string()))
    }

    fn spec(&self) -> ToolSpec {
        ToolSpec::new(
            OUTPUT_TOOL_NAME,
            OUTPUT_TOOL_DESCRIPTION,
            self.schema.clone(),
        )
    }
}
