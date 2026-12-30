// Copyright 2026 btcm-agent Project Authors. Licensed under Apache-2.0.

use std::collections::HashMap;
use std::sync::Arc;

use super::error::ToolError;
use super::{SearchTool, Tool, ToolSpec};

/* pub type ToolFunc = for<'a> fn(Vec<&'a str>) -> Pin<Box<dyn Future<Output = Result<String, ToolError>> + 'a>>; */

#[derive(Clone, Default)]
pub struct ToolBox {
    tools: HashMap<String, Arc<dyn Tool>>,
}

impl ToolBox {
    pub fn with_builtin() -> Self {
        let mut toolbox = ToolBox::default();
        if let Ok(search) = SearchTool::from_env() {
            toolbox.add(search).unwrap();
        }
        toolbox
    }

    pub fn add(&mut self, tool: impl Tool + 'static) -> Result<(), ToolError> {
        self.add_shared(Arc::new(tool))
    }

    pub fn add_shared(&mut self, tool: Arc<dyn Tool>) -> Result<(), ToolError> {
        let spec = tool.spec();
        let name = spec.name.trim();

        if name.is_empty() {
            return Err(ToolError::other("工具名称不能为空".to_string()));
        }

        if self.tools.contains_key(name) {
            return Err(ToolError::other(format!("工具 `{name}` 已注册")));
        }

        self.tools.insert(name.to_string(), tool);
        Ok(())
    }

    pub fn list(&self) -> Vec<ToolSpec> {
        let mut specs: Vec<ToolSpec> = self.tools.values().map(|tool| tool.spec()).collect();
        specs.sort_by(|a, b| a.name.cmp(&b.name));
        specs
    }

    pub fn get(&self, name: &str) -> Result<Arc<dyn Tool>, ToolError> {
        self.tools
            .get(name)
            .cloned()
            .ok_or_else(|| ToolError::other(format!("工具 `{name}` 不存在")))
    }
}
