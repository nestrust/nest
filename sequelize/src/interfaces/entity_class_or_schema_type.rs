//! Source: `sequelize-upstream/lib/sequelize.module.ts` `entities: Function[]`.

use std::any::{TypeId, type_name};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ModelClass {
    Model { type_id: TypeId, name: String },
}

impl ModelClass {
    pub fn of<T: 'static>() -> Self {
        Self::Model {
            type_id: TypeId::of::<T>(),
            name: short_type_name(type_name::<T>()).to_string(),
        }
    }

    pub fn named(name: impl Into<String>) -> Self {
        Self::Model {
            type_id: TypeId::of::<()>(),
            name: name.into(),
        }
    }

    pub fn name(&self) -> &str {
        match self {
            Self::Model { name, .. } => name,
        }
    }

    pub fn repository_name(&self) -> String {
        format!("{}Repository", self.name())
    }
}

fn short_type_name(name: &str) -> &str {
    name.rsplit("::").next().unwrap_or(name)
}
