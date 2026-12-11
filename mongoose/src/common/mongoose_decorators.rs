//! Port map for upstream `lib/common/mongoose.decorators.ts`.

use crate::common::mongoose_utils::{getConnectionToken, getModelToken};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InjectionToken {
    pub token: String,
}

pub fn InjectModel(model: &str, connectionName: Option<&str>) -> InjectionToken {
    InjectionToken {
        token: getModelToken(model, connectionName),
    }
}

pub fn InjectConnection(name: Option<&str>) -> InjectionToken {
    InjectionToken {
        token: getConnectionToken(name),
    }
}
