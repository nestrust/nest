//! Upstream source: `../nest-cli/lib/configuration/configuration.loader.ts`.

pub trait ConfigurationLoader: super::ConfigurationLoader {}

impl<T> ConfigurationLoader for T where T: super::ConfigurationLoader {}
