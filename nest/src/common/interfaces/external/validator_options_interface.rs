//! Port path for upstream `packages/common/interfaces/external/validator-options.interface`.

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ValidatorOptions {
    pub skip_missing_properties: bool,
    pub whitelist: bool,
    pub forbid_non_whitelisted: bool,
}
