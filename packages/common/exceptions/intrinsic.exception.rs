use std::fmt;

#[derive(Clone, Debug)]
pub struct IntrinsicException(pub String);
impl fmt::Display for IntrinsicException {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}
impl std::error::Error for IntrinsicException {}
