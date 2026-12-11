//! Source: nestjs-upstream/packages/core/discovery/discovery-module.ts.

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DiscoveryModule;

impl DiscoveryModule {
    pub fn providers() -> [&'static str; 2] {
        ["MetadataScanner", "DiscoveryService"]
    }

    pub fn exports() -> [&'static str; 2] {
        ["MetadataScanner", "DiscoveryService"]
    }
}
