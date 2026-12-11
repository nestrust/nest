//! Coordinator port for upstream `microservices-module.ts`.

use crate::microservices::listeners_controller::ListenersController;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MicroservicesModule {
    pub listeners_controller: ListenersController,
}

impl MicroservicesModule {
    pub fn new() -> Self {
        Self::default()
    }
}
