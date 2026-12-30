// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.
use std::io::Write;

use btcm_agent::agent::config::AgentConfig;
use btcm_agent::agent::error::AgentError;
use btcm_agent::agent::{Agent, AgentInput, StreamEvent};
use btcm_agent::tools::ToolBox;
use futures::StreamExt;

#[tokio::main]
async fn main() -> Result<(), AgentError> {
    dotenvy::dotenv().ok();
    let question = std::env::args().skip(1).collect::<Vec<String>>().join(" ");

    let agent = Agent::new(AgentConfig::from_env()?)?;
    tracing::info!("current_session_id {}", agent.session_id());
    let mut stream = agent.run_stream(AgentInput::new(question)).await;
    let mut thinking = false;

    while let Some(event) = stream.next().await {
        match event? {
            StreamEvent::Reasoning(text) => {
                if !thinking {
                    println!("\n💭 思考:");
                    thinking = true;
                }
                print!("{text}");
                std::io::stdout().flush()?;
            }
            StreamEvent::Text(text) => {
                if thinking {
                    println!();
                    thinking = false;
                }
                print!("{text}");
                std::io::stdout().flush()?;
            }
            StreamEvent::ToolCall {
                name, arguments, ..
            } => {
                println!("\n🔧 调用工具 {name} {arguments}");
                thinking = false;
            }
            StreamEvent::ToolResult {
                name,
                content,
                is_error,
                ..
            } => {
                let mark = if is_error { "❌" } else { "✅" };
                println!("{mark} {name}: {content}");
            }
            StreamEvent::Done(output) => {
                println!("\n=== 最终答案 ===\n{output}");
            }
        }
    }

    Ok(())
}
