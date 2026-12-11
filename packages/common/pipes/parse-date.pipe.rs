use super::{
    PipeOptions,
    native_pipe::{NativePipe, TransformFuture, asHttpValue, native_pipe},
};
use crate::{HttpError, HttpValue, Instance, contracts::pipe::PipeArgumentMetadata};
use chrono::{DateTime, NaiveDate, NaiveDateTime, Utc};
use std::sync::Arc;
const INVALID_DATE: &str = "Validation failed (invalid date format)";

#[derive(Clone, Default)]
pub struct ParseDatePipeOptions {
    pub default: Option<Arc<dyn Fn() -> DateTime<Utc> + Send + Sync>>,
    pub pipe: PipeOptions,
}

#[derive(Clone, Default)]
pub struct ParseDatePipe {
    options: ParseDatePipeOptions,
}
impl ParseDatePipe {
    pub fn new(options: ParseDatePipeOptions) -> Self {
        Self { options }
    }
    pub fn transform(&self, value: &HttpValue) -> Result<Option<DateTime<Utc>>, HttpError> {
        match value {
            HttpValue::Null => {
                if let Some(default) = &self.options.default {
                    return Ok(Some(default()));
                }
                if self.options.pipe.optional {
                    return Ok(None);
                }
                Err(self
                    .options
                    .pipe
                    .error("Validation failed (no Date provided)"))
            }
            HttpValue::String(text) if text.is_empty() => Err(self
                .options
                .pipe
                .error("Validation failed (no Date provided)")),
            HttpValue::String(text) => parseDate(text)
                .map(Some)
                .ok_or_else(|| self.options.pipe.error(INVALID_DATE)),
            HttpValue::Number(_) | HttpValue::Integer(_) | HttpValue::Unsigned(_) => {
                super::parse_float_pipe::parseFinite(value)
                    .and_then(|value| DateTime::from_timestamp_millis(value as i64))
                    .map(Some)
                    .ok_or_else(|| self.options.pipe.error(INVALID_DATE))
            }
            _ => Err(self.options.pipe.error(INVALID_DATE)),
        }
    }
}
impl NativePipe for ParseDatePipe {
    fn run(self: Arc<Self>, value: Instance, _: PipeArgumentMetadata) -> TransformFuture {
        Box::pin(async move {
            if value.is::<DateTime<Utc>>() {
                return Ok(value);
            }
            let input = asHttpValue(&value).ok_or_else(|| self.options.pipe.error(INVALID_DATE))?;
            match self.transform(&input)? {
                Some(date) => Ok(Arc::new(date) as Instance),
                None => Ok(value),
            }
        })
    }
}
native_pipe!(ParseDatePipe);

fn parseDate(value: &str) -> Option<DateTime<Utc>> {
    let value = value.trim();
    if let Ok(date) =
        DateTime::parse_from_rfc3339(value).or_else(|_| DateTime::parse_from_rfc2822(value))
    {
        return Some(date.to_utc());
    }
    for format in [
        "%Y-%m-%dT%H:%M:%S%.f",
        "%Y-%m-%dT%H:%M",
        "%Y-%m-%d %H:%M:%S%.f",
        "%Y-%m-%d %H:%M",
        "%b %d %H:%M:%S %Y",
        "%d %b %Y %H:%M:%S",
    ] {
        if let Ok(date) = NaiveDateTime::parse_from_str(value, format) {
            return Some(date.and_utc());
        }
    }
    for format in [
        "%Y-%m-%d",
        "%Y/%m/%d",
        "%Y %m %d",
        "%m/%d/%Y",
        "%m/%d/%y",
        "%m.%d.%y",
        "%b %d %Y",
        "%b %d, %Y",
        "%d %b %Y",
        "%d-%b-%Y",
        "%Y-%b-%d",
        "%Y %b %d",
        "%B %d, %Y",
        "%B %d %Y",
    ] {
        if let Ok(date) = NaiveDate::parse_from_str(value, format) {
            return date.and_hms_opt(0, 0, 0).map(|date| date.and_utc());
        }
    }
    for (format, date) in [
        ("%Y-%m-%d", format!("{value}-01")),
        ("%Y-%m-%d", format!("{value}-01-01")),
        ("%m/%d/%Y", format!("{value}/2001")),
        ("%b %d %Y", format!("{value} 2001")),
    ] {
        if let Ok(date) = NaiveDate::parse_from_str(&date, format) {
            return date.and_hms_opt(0, 0, 0).map(|date| date.and_utc());
        }
    }
    None
}
