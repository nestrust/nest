//! Source: nestjs-upstream/packages/common/utils/validate-each.util.ts.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidDecoratorItemException {
    message: String,
}

impl InvalidDecoratorItemException {
    pub fn new(
        decorator: impl AsRef<str>,
        item: impl AsRef<str>,
        context: impl AsRef<str>,
    ) -> Self {
        Self {
            message: format!(
                "Invalid {} passed to {}() decorator ({}).",
                item.as_ref(),
                decorator.as_ref(),
                context.as_ref()
            ),
        }
    }

    pub fn what(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for InvalidDecoratorItemException {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.what())
    }
}

impl std::error::Error for InvalidDecoratorItemException {}

pub fn validate_each<T>(
    context_name: Option<&str>,
    values: &[T],
    mut predicate: impl FnMut(&T) -> bool,
    decorator: impl AsRef<str>,
    item: impl AsRef<str>,
) -> Result<bool, InvalidDecoratorItemException> {
    let Some(context_name) = context_name.filter(|name| !name.is_empty()) else {
        return Ok(true);
    };

    if values.iter().any(|value| !predicate(value)) {
        return Err(InvalidDecoratorItemException::new(
            decorator,
            item,
            context_name,
        ));
    }

    Ok(true)
}
