//! Source: nestjs-upstream/packages/common/enums/version-type.enum.ts.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VersionType {
    Uri,
    Header,
    MediaType,
    Custom,
}
