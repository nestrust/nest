//! Port path for upstream `packages/common/interfaces/hooks`.

pub mod before_application_shutdown_interface;
pub mod on_application_bootstrap_interface;
pub mod on_application_shutdown_interface;
pub mod on_destroy_interface;
pub mod on_init_interface;

pub use before_application_shutdown_interface::BeforeApplicationShutdown;
pub use on_application_bootstrap_interface::OnApplicationBootstrap;
pub use on_application_shutdown_interface::OnApplicationShutdown;
pub use on_destroy_interface::OnModuleDestroy;
pub use on_init_interface::OnModuleInit;
