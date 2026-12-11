//! Port path for upstream `packages/common/decorators/core`.

pub mod apply_decorators;
pub mod bind_decorator;
pub mod catch_decorator;
pub mod controller_decorator;
pub mod dependencies_decorator;
pub mod exception_filters_decorator;
pub mod inject_decorator;
pub mod injectable_decorator;
pub mod optional_decorator;
pub mod set_metadata_decorator;
pub mod use_guards_decorator;
pub mod use_interceptors_decorator;
pub mod use_pipes_decorator;
pub mod version_decorator;

pub use apply_decorators::{CommonDecorator, DecoratorMetadata, DecoratorTarget, apply_decorators};
pub use bind_decorator::{Bind, BoundParamDecorator};
pub use catch_decorator::catch;
pub use controller_decorator::Controller;
pub use dependencies_decorator::{Dependencies, DependencyInput};
pub use exception_filters_decorator::{
    DecoratorCapabilities, DecoratorItem, EnhancerDecoratorKind, UseEnhancers, use_filters,
};
pub use inject_decorator::inject;
pub use injectable_decorator::Injectable;
pub use optional_decorator::optional;
pub use set_metadata_decorator::{MetadataValue, SetMetadata};
pub use use_guards_decorator::use_guards;
pub use use_interceptors_decorator::use_interceptors;
pub use use_pipes_decorator::use_pipes;
