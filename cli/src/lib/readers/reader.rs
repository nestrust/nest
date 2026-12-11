//! Upstream source: `../nest-cli/lib/readers/reader.ts`.

pub type ReaderFileLackPermissionsError = super::ReaderFileLackPermissionsError;

pub trait Reader: super::Reader {}

impl<T> Reader for T where T: super::Reader {}
