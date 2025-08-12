use gpui::*;
use project::*;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(
    Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone, Serialize, Deserialize, JsonSchema,
)]
pub struct ThreadId(Arc<str>);

pub struct Thread {
    id: ThreadId,
    project: Entity<Project>,
}

impl Thread {
    pub fn new(id: &str, project: Entity<Project>) -> Thread {
        let id = ThreadId(Arc::from(id));
        Thread { id, project }
    }
    pub fn set_configured_model(&mut self, cx: &mut Context<Self>) {}

    pub fn project(&self) -> &Entity<Project> {
        &self.project
    }
}
