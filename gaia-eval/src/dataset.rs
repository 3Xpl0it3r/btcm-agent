// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use crate::error::GaiaEvalError;
use crate::types::{GaiaRow, HfResponse};

// 获取gaia 数据集
pub async fn load_gaia_level1() -> Result<Vec<GaiaRow>, GaiaEvalError> {
    let token = std::env::var("HF_TOKEN")
        .map_err(|e| GaiaEvalError::config(format!("环境变量 HF_TOKEN 不存在: {e}")))?;
    let client = reqwest::Client::new();

    let response = client
        .get("https://datasets-server.huggingface.co/rows")
        .query(&[
            ("dataset", "gaia-benchmark/GAIA"),
            ("config", "2023_level1"),
            ("split", "validation"),
            ("offset", "0"),
            ("length", "10"),
        ])
        .bearer_auth(token)
        .send()
        .await?
        .json::<HfResponse>()
        .await?;
    Ok(response.rows.into_iter().map(|r| r.row).collect())
}
