// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use crate::agent::{Agent, AgentInput};

use super::error::TeamError;

// TeamInput[#TODO] (shoule add some comments )
pub struct TeamInput {
    content: String,
}

impl TeamInput {
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
        }
    }
}

pub struct TeamOutput {
    content: String,
}

impl TeamOutput {
    pub fn content(self) -> String {
        self.content
    }
}

/// team执行模型，是穿行，并行
#[derive(Clone, Copy, Default)]
pub enum TeamMode {
    // 顺序执行
    #[default]
    Sequential,
    // 并行执行
    Parallel,
    // 由leader决定
    LeaderFollower,
    // 共识模式,几个讨论,直到达成一致
    Consenus,
}

pub struct Team {
    pub(super) id: String,
    pub(super) name: String,
    pub(super) mode: TeamMode,
    pub(super) leader: Option<Agent>,
    pub(super) agents: Vec<Agent>,
}

impl Team {
    pub async fn run(&mut self, input: TeamInput) -> Result<TeamOutput, TeamError> {
        match self.mode {
            TeamMode::Sequential => self.run_sequential(input).await,
            TeamMode::Parallel => self.run_paraller(input).await,
            TeamMode::LeaderFollower => self.run_leader_follower(input).await,
            TeamMode::Consenus => self.run_consenus(input).await,
        }
    }

    async fn run_sequential(&mut self, input: TeamInput) -> Result<TeamOutput, TeamError> {
        let mut current_input = input.content;
        let mut agnt_output = Vec::with_capacity(self.agents.len());
        for agent in self.agents.iter_mut() {
            let output = agent.run(AgentInput::new(current_input.clone())).await?;
            current_input = output.content.clone();
            agnt_output.push(output);
        }

        let finale_answer = agnt_output
            .last()
            .map(|e| e.content.clone())
            .unwrap_or(String::default());
        Ok(TeamOutput {
            content: finale_answer,
        })
    }

    async fn run_paraller(&mut self, input: TeamInput) -> Result<TeamOutput, TeamError> {
        if self.agents.is_empty() {
            return Ok(TeamOutput {
                content: String::new(),
            });
        }

        let futures = self.agents.iter_mut().map(|agent| {
            let content = input.content.clone();
            async move { agent.run(AgentInput::new(content)).await }
        });

        let outputs = futures::future::try_join_all(futures).await?;

        let content = outputs
            .into_iter()
            .map(|output| output.content)
            .collect::<Vec<_>>()
            .join("\n\n");

        Ok(TeamOutput { content })
    }

    async fn run_leader_follower(&mut self, input: TeamInput) -> Result<TeamOutput, TeamError> {
        todo!()
    }

    async fn run_consenus(&mut self, input: TeamInput) -> Result<TeamOutput, TeamError> {
        todo!()
    }
}
