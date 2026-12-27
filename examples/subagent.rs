// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use btcm_agent::agent::SubAgentTool;
use btcm_agent::agent::config::AgentConfig;
use btcm_agent::agent::error::AgentError;
use btcm_agent::agent::{Agent, AgentInput};
use btcm_agent::tools::ToolBox;

#[tokio::main]
async fn main() -> Result<(), AgentError> {
    dotenvy::dotenv().ok();
    let question = std::env::args().skip(1).collect::<Vec<String>>().join(" ");

    let config = AgentConfig::from_env()?;

    let mut research_toolbox = ToolBox::default();
    research_toolbox
        .add(SubAgentTool::new(
            "ask_researcher",
            config.clone(),
            "向研究专家提问事实性问题，获取简洁准确的回答",
            "你是一名研究专家。当被问及问题时，请用 2-3 句话给出简洁、基于事实的回答。",
        ))
        .expect("注册研究专家工具失败");

    let orchestrator = Agent::new(config)?
        .system_prompt("你是一名任务编排者。当用户提出事实性问题时，请通过 ask_researcher 工具将问题委派给研究专家，然后总结其回答。")
        .toolbox(research_toolbox)?
        .max_steps(5);
    println!("current_session_id {}", orchestrator.session_id());

    let answer = orchestrator.run(AgentInput::new(question)).await?;
    println!("\n=== 最终答案 ===\n{answer}");

    Ok(())
}
