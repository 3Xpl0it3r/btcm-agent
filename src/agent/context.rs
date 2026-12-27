// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use std::sync::Arc;

use crate::session::Session;

#[derive(Clone, Default)]
pub struct RunContext {
    pub session: Option<Arc<Session>>,
}

impl RunContext {
    pub fn new(session: Arc<Session>) -> Self {
        Self {
            session: Some(session),
        }
    }

    pub fn anonymous() -> Self {
        Self::default()
    }
}
