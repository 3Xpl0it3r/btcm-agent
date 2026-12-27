use std::path::Path;
// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use btcm_agent::agent::config::AgentConfig;
use btcm_agent::agent::error::AgentError;
use btcm_agent::agent::{Agent, AgentInput};
#[tokio::main]
async fn main() -> Result<(), AgentError> {
    dotenvy::from_path(Path::new(".env_mota")).expect(".env not found");

    let mut session_id = None;
    let mut question_parts = Vec::new();
    let mut args = std::env::args().skip(1);

    while let Some(arg) = args.next() {
        if arg == "-s" {
            let value = args
                .next()
                .ok_or_else(|| AgentError::other("参数 -s 需要指定 session id"))?;
            session_id = Some(value);
        } else if let Some(value) = arg.strip_prefix("-s=") {
            if value.is_empty() {
                return Err(AgentError::other("参数 -s 需要指定 session id"));
            }
            session_id = Some(value.to_string());
        } else {
            question_parts.push(arg);
        }
    }

    let question = question_parts.join(" ");

    let agent = Agent::new(AgentConfig::from_env()?)?;
    let agent = match session_id {
        Some(id) => agent.with_session_id(id)?,
        None => agent,
    };
    println!("current_session_id {}", agent.session_id());
    let output = agent.run(AgentInput::new(question)).await?;
    println!("{output}");

    Ok(())
}
