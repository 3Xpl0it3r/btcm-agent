// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use btcm_agent::agent::Agent;
use btcm_agent::agent::config::AgentConfig;
use btcm_agent::team::TeamInput;
use btcm_agent::team::builder::TeamBuilder;
use btcm_agent::team::error::TeamError;
use btcm_agent::tools::ToolBox;

#[tokio::main]
async fn main() -> Result<(), TeamError> {
    dotenvy::dotenv().ok();

    let researcher = Agent::new(AgentConfig::from_env()?)?
        .system_prompt("你是一名研究专家。请分析主题并提供关键事实。");

    let analyst = Agent::new(AgentConfig::from_env()?)?
        .system_prompt("你是一名分析师。请根据研究发现提炼洞察。");

    let writer = Agent::new(AgentConfig::from_env()?)?
        .system_prompt("你是一名写作者。请根据洞察撰写简洁的总结。");

    let mut team = TeamBuilder::new("default_team")
        .add_agent(researcher)
        .add_agent(analyst)
        .add_agent(writer)
        .build();

    let output = team
        .run(TeamInput::new("分析人工智能对社会就业影响"))
        .await?;
    println!("team work finished, result is: {}", output.content());

    Ok(())
}
