//! Port path for upstream `packages/common/interfaces/external/validator-package.interface`.

pub trait ValidatorPackage {
    fn validate(&self) {}
}
