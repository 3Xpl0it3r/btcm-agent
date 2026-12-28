// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

pub mod dataset;
pub mod error;
pub mod evaluator;
pub mod solve;
pub mod types;

use std::path::Path;

use btcm_agent::agent::{Agent, AgentConfig};
use tokio::task::JoinSet;
use tracing::Level;
use tracing_subscriber::FmtSubscriber;

use self::dataset::load_gaia_level1;
use self::error::GaiaEvalError;
use self::evaluator::evaluate_gaia_single;
use self::types::{GaiaEvalResult, GaiaOutput};

// GAIA 官方 prompt
pub const GAIA_PROMPT_GOV: &str = r#"
You are a general AI assistant. I will ask you a question. Report your thoughts, and finish your answer with the following template: FINAL ANSWER: [YOUR FINAL ANSWER].
YOUR FINAL ANSWER should be a number OR as few words as possible OR a comma separated list of numbers and/or strings.
If you are asked for a number, don't use comma to write your number neither use units such as $ or percent sign unless specified otherwise.
Always answer in the unit requested by the question. For example, if the question asks "how many thousand hours", output the number of thousand hours (e.g. 17), not the number of hours (e.g. 17000).
If you are asked for a string, don't use articles, neither abbreviations (e.g. for cities), and write the digits in plain text unless specified otherwise.
If you are asked for a comma separated list, apply the above rules depending of whether the element to be put in the list is a number or a string.
"#;

#[tokio::main]
async fn main() -> Result<(), GaiaEvalError> {
    dotenvy::from_path(Path::new(".env")).expect(".env not found");
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .finish();
    tracing::subscriber::set_global_default(subscriber).unwrap();

    let problems = load_gaia_level1().await?;

    let mut set = JoinSet::new();
    for problem in problems.iter() {
        let problem = problem.clone();
        set.spawn(async move {
            let agent = Agent::new(AgentConfig::from_env()?)?
                .system_prompt(GAIA_PROMPT_GOV)
                .output_type::<GaiaOutput>()?;
            let eval = evaluate_gaia_single(agent, problem).await?;
            Ok::<GaiaEvalResult, GaiaEvalError>(eval)
        });
    }

    let mut results: Vec<GaiaEvalResult> = Vec::new();
    while let Some(result) = set.join_next().await {
        match result {
            Ok(Ok(eval)) => {
                tracing::info!(
                    "eval success: {}",
                    serde_json::to_string_pretty(&eval).unwrap_or_default()
                );
                results.push(eval)
            }
            Ok(Err(e)) => tracing::error!("eval failed: {e}"),
            Err(e) => tracing::error!("task paniced: {e}"),
        }
    }

    let total = results.len();
    let corrected = results.iter().filter(|e| e.correct).count();
    tracing::info!("total: {total}, corrected: {corrected}");

    Ok(())
}
