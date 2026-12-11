//! Port path for upstream `packages/common/interfaces/microservices/nest-microservice-options.interface`.

use crate::common::interfaces::nest_application_context_options_interface::NestApplicationContextOptions;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NestMicroserviceOptions {
    pub context: NestApplicationContextOptions,
}
