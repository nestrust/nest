//! Compatibility marker for the upstream `Sequelize` connection class.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Connection;

pub fn resolve_sequelize_export(export_name: &str) -> Option<&'static str> {
    match export_name {
        "Sequelize" | "Connection" => Some("Connection"),
        _ => None,
    }
}
