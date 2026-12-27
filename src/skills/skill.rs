// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.
pub trait Skill {
    fn name(&self) -> String;
    fn description(&self) -> String;
    fn instructions(&self) -> String;
}
