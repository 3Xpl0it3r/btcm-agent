// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

// gaia API格式
#[derive(Deserialize, Debug)]
pub struct HfResponse {
    pub rows: Vec<HfRow>,
}

#[derive(Deserialize, Debug)]
pub struct HfRow {
    pub row: GaiaRow,
}

#[derive(Deserialize, Clone, Debug)]
pub struct GaiaRow {
    pub task_id: String,
    #[serde(rename = "Question")]
    pub question: String,
    #[serde(rename = "Level")]
    pub level: String,
    #[serde(rename = "Final answer")]
    pub final_answer: String,
}

//   大模型返回的格式
#[derive(JsonSchema, Serialize, Deserialize, Debug)]
pub struct GaiaOutput {
    pub is_solvable: bool,
    pub unsolvable_reason: String,
    pub final_answer: String,
}

// gaia 测试结果
#[derive(Serialize, Debug, Clone)]
pub struct GaiaEvalResult {
    pub question: String,
    pub task_id: String,
    pub model: String,
    pub correct: bool,
    pub is_solvable: Option<bool>,
    pub prediction: Option<String>,
    pub answer: String,
    pub unsolvable_reason: Option<String>,
    pub error: Option<String>,
}
