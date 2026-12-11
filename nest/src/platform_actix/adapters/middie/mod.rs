//! Middie adapter port from upstream `adapters/middie`.

pub mod actix_middie;

pub use actix_middie::{
    ActixMiddie, MiddieCompleted, MiddieConfig, MiddieEngine, MiddieHook, MiddieRequest,
    MiddieResponse,
};
