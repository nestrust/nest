use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidDecoratorItemException(pub String);
impl fmt::Display for InvalidDecoratorItemException {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}
impl std::error::Error for InvalidDecoratorItemException {}

pub fn validateEach<T>(
    target: &str,
    values: &[T],
    decorator: &str,
    predicate: impl Fn(&T) -> bool,
) -> Result<(), InvalidDecoratorItemException> {
    if values.iter().all(predicate) {
        Ok(())
    } else {
        Err(InvalidDecoratorItemException(format!(
            "Invalid {decorator} item in {target}"
        )))
    }
}
