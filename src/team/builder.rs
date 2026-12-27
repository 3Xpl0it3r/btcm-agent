// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use crate::agent::Agent;
use crate::utils::random_id;

use super::team::{Team, TeamMode};

const TEAM_ID_PREFIX: &str = "team";

#[derive(Default)]
pub struct TeamBuilder {
    id: String,
    name: String,
    mode: TeamMode,

    leader: Option<Agent>,
    agents: Vec<Agent>,
}

impl TeamBuilder {
    pub fn new(name: impl Into<String>) -> Self {
        TeamBuilder {
            id: random_id(TEAM_ID_PREFIX),
            name: name.into(),
            mode: TeamMode::Sequential,
            ..Default::default()
        }
    }

    pub fn leader(mut self, agent: Agent) -> Self {
        self.leader = Some(agent);
        self
    }

    pub fn add_agent(mut self, agent: Agent) -> Self {
        self.agents.push(agent);
        self
    }

    pub fn build(self) -> Team {
        Team {
            id: self.id,
            name: self.name,
            mode: self.mode,
            leader: self.leader,
            agents: self.agents,
        }
    }
}
