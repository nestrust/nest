#[path = "validation.pipe.rs"]
mod validation_pipe;

pub use class_transformer;
pub use class_validator;
pub use mapped_types;
pub use validation_pipe::with_class_validator;
