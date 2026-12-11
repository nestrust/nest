//! Source: nestjs-upstream/packages/common/pipes/default-value.pipe.ts.

pub struct DefaultValuePipe<T> {
    pub default_value: T,
}

impl<T> DefaultValuePipe<T> {
    pub fn new(default_value: T) -> Self {
        Self { default_value }
    }

    pub fn transform_option(&self, value: Option<T>) -> T
    where
        T: Clone,
    {
        value.unwrap_or_else(|| self.default_value.clone())
    }

    pub fn transform_empty_str<'a>(&'a self, value: Option<&'a str>) -> &'a str
    where
        T: AsRef<str>,
    {
        match value {
            Some(value) if !value.is_empty() => value,
            _ => self.default_value.as_ref(),
        }
    }
}
