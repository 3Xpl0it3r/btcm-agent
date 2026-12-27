// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use backon::{ExponentialBuilder, Retryable};
use btcm_agent::agent::{Agent, AgentInput, AgentOutput};

use crate::error::GaiaEvalError;

pub async fn solve_problem_with_retry(
    agent: Agent,
    question: &str,
) -> Result<AgentOutput, GaiaEvalError> {
    let op = || async {
        agent
            .run(AgentInput::new(question.to_string()))
            .await
            .map_err(GaiaEvalError::from)
    };
    op.retry(ExponentialBuilder::default().with_max_times(3))
        .await
}
