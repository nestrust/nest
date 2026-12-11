#[path = "node-adapter.rs"]
pub mod node_adapter;
pub use node_adapter as hyper_adapter;
pub use node_adapter::{HyperHttpAdapter, NodeAdapter};
