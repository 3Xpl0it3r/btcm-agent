use btcm_agent::agent::Agent;

use crate::error::GaiaEvalError;
use crate::solve::solve_problem_with_retry;
use crate::types::{GaiaEvalResult, GaiaOutput, GaiaRow};

pub fn is_correct(prediction: &str, answer: &str) -> bool {
    if prediction.is_empty() {
        false
    } else {
        prediction.trim().to_lowercase() == answer.trim().to_lowercase()
    }
}

pub async fn evaluate_gaia_single(
    agent: Agent,
    problem: GaiaRow,
) -> Result<GaiaEvalResult, GaiaEvalError> {
    let model = agent.model_id().to_string();
    let result = solve_problem_with_retry(agent, &problem.question).await;
    match result {
        Ok(ref agent_output) => {
            let parsed: Result<GaiaOutput, serde_json::Error> = match &agent_output.structured {
                Some(value) => serde_json::from_value(value.clone()),
                None => serde_json::from_str(&agent_output.content),
            };
            match parsed {
                Ok(output) => Ok(GaiaEvalResult {
                    question: problem.question,
                    task_id: problem.task_id,
                    model,
                    correct: is_correct(&output.final_answer, &problem.final_answer),
                    is_solvable: Some(true),
                    prediction: Some(output.final_answer),
                    answer: problem.final_answer,
                    unsolvable_reason: Some(output.unsolvable_reason),
                    error: None,
                }),
                Err(err) => {
                    let preview: String = agent_output.content.chars().take(200).collect();
                    Ok(GaiaEvalResult {
                        question: problem.question,
                        task_id: problem.task_id,
                        model,
                        correct: false,
                        is_solvable: None,
                        prediction: None,
                        answer: problem.final_answer,
                        unsolvable_reason: None,
                        error: Some(format!("解析模型输出失败: {err}; 原始输出: {preview}")),
                    })
                }
            }
        }
        Err(err) => Ok(GaiaEvalResult {
            question: problem.question,
            task_id: problem.task_id,
            model,
            correct: false,
            is_solvable: None,
            prediction: None,
            answer: problem.final_answer,
            unsolvable_reason: None,
            error: Some(err.to_string()),
        }),
    }
}
