//! Source: nestjs-upstream/packages/common/pipes/parse-uuid.pipe.ts.

use super::ParsePipeError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UuidVersion {
    V3,
    V4,
    V5,
    V7,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParseUuidPipe {
    pub version: Option<UuidVersion>,
    pub optional: bool,
}

impl ParseUuidPipe {
    pub fn new() -> Self {
        Self {
            version: None,
            optional: false,
        }
    }

    pub fn version(mut self, version: UuidVersion) -> Self {
        self.version = Some(version);
        self
    }

    pub fn optional(mut self) -> Self {
        self.optional = true;
        self
    }

    pub fn transform<'a>(&self, value: &'a str) -> Result<&'a str, ParsePipeError> {
        if is_uuid(value, self.version) {
            Ok(value)
        } else {
            Err(ParsePipeError::new(
                "ParseUuidPipe",
                value,
                "Validation failed (uuid is expected)",
            ))
        }
    }

    pub fn transform_option<'a>(
        &self,
        value: Option<&'a str>,
    ) -> Result<Option<&'a str>, ParsePipeError> {
        match value {
            Some(value) => self.transform(value).map(Some),
            None if self.optional => Ok(None),
            None => Err(ParsePipeError::new(
                "ParseUuidPipe",
                "",
                "Validation failed (uuid is expected)",
            )),
        }
    }
}

impl Default for ParseUuidPipe {
    fn default() -> Self {
        Self::new()
    }
}

fn is_uuid(value: &str, version: Option<UuidVersion>) -> bool {
    let mut groups = value.split('-');
    let (Some(a), Some(b), Some(c), Some(d), Some(e), None) = (
        groups.next(),
        groups.next(),
        groups.next(),
        groups.next(),
        groups.next(),
        groups.next(),
    ) else {
        return false;
    };
    if [a, b, c, d, e]
        .iter()
        .zip([8, 4, 4, 4, 12])
        .any(|(part, len)| part.len() != len || !part.chars().all(|ch| ch.is_ascii_hexdigit()))
    {
        return false;
    }
    match version {
        Some(UuidVersion::V3) => c.starts_with('3'),
        Some(UuidVersion::V4) => c.starts_with('4') && matches_variant(d),
        Some(UuidVersion::V5) => c.starts_with('5') && matches_variant(d),
        Some(UuidVersion::V7) => c.starts_with('7') && matches_variant(d),
        None => true,
    }
}

fn matches_variant(group: &str) -> bool {
    matches!(
        group.as_bytes().first().map(u8::to_ascii_lowercase),
        Some(b'8' | b'9' | b'a' | b'b')
    )
}
