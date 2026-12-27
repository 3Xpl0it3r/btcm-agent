// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.
pub mod builder;
pub mod error;
mod team;

pub mod builtin;
pub use team::{Team, TeamInput, TeamMode, TeamOutput};
