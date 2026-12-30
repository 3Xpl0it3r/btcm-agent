// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use btcm_agent::agent::config::AgentConfig;
use btcm_agent::agent::error::AgentError;
use btcm_agent::agent::{Agent, AgentInput};
use btcm_agent::tools::ToolBox;

#[tokio::main]
async fn main() -> Result<(), AgentError> {
    dotenvy::dotenv().ok();
    let question = std::env::args().skip(1).collect::<Vec<String>>().join(" ");

    let agent = Agent::new(AgentConfig::from_env()?)?;
    tracing::info!("current_session_id {}", agent.session_id());
    let output = agent.run(AgentInput::new(question)).await?;
    tracing::info!("{output}");

    Ok(())
}
