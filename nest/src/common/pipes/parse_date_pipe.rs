//! Source: nestjs-upstream/packages/common/pipes/parse-date.pipe.ts.

use super::ParsePipeError;

pub struct ParseDatePipe {
    pub optional: bool,
}

impl ParseDatePipe {
    pub fn new() -> Self {
        Self { optional: false }
    }

    pub fn optional(mut self) -> Self {
        self.optional = true;
        self
    }

    pub fn transform(&self, value: impl AsRef<str>) -> Result<ParsedDate, ParsePipeError> {
        let value = value.as_ref().trim();
        if value.is_empty() {
            return Err(ParsePipeError::new(
                "ParseDatePipe",
                value,
                "Validation failed (no Date provided)",
            ));
        }
        if !is_valid_date_input(value) {
            return Err(ParsePipeError::new(
                "ParseDatePipe",
                value,
                "Validation failed (invalid date format)",
            ));
        }
        Ok(ParsedDate {
            raw: value.to_owned(),
        })
    }

    pub fn transform_option(
        &self,
        value: Option<impl AsRef<str>>,
    ) -> Result<Option<ParsedDate>, ParsePipeError> {
        match value {
            Some(value) => self.transform(value).map(Some),
            None if self.optional => Ok(None),
            None => Err(ParsePipeError::new(
                "ParseDatePipe",
                "",
                "Validation failed (no Date provided)",
            )),
        }
    }
}

impl Default for ParseDatePipe {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedDate {
    pub raw: String,
}

fn is_valid_date_input(value: &str) -> bool {
    if is_finite_number(value) {
        return true;
    }
    is_valid_iso_like_date(value)
}

fn is_finite_number(value: &str) -> bool {
    value
        .parse::<f64>()
        .map(|number| number.is_finite())
        .unwrap_or(false)
}

fn is_valid_iso_like_date(value: &str) -> bool {
    let (date, time) = match value.split_once('T').or_else(|| value.split_once(' ')) {
        Some((date, time)) => (date, Some(time)),
        None => (value, None),
    };
    let mut parts = date.split('-');
    let (Some(year), Some(month), Some(day), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return false;
    };
    if year.len() != 4 || month.len() != 2 || day.len() != 2 {
        return false;
    }
    let (Ok(year), Ok(month), Ok(day)) =
        (year.parse::<i32>(), month.parse::<u8>(), day.parse::<u8>())
    else {
        return false;
    };
    if month == 0 || month > 12 {
        return false;
    }
    let max_day = days_in_month(year, month);
    if day == 0 || day > max_day {
        return false;
    }
    time.is_none_or(is_valid_time_suffix)
}

fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 0,
    }
}

fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

fn is_valid_time_suffix(value: &str) -> bool {
    let without_utc_suffix = value.strip_suffix('Z').unwrap_or(value);
    let value = without_utc_suffix
        .split_once('+')
        .map(|(time, offset)| (time, Some(offset)))
        .or_else(|| {
            without_utc_suffix
                .rsplit_once('-')
                .filter(|(time, _)| time.contains(':'))
                .map(|(time, offset)| (time, Some(offset)))
        })
        .unwrap_or((without_utc_suffix, None));

    if let Some(offset) = value.1 {
        let mut parts = offset.split(':');
        let (Some(hour), Some(minute), None) = (parts.next(), parts.next(), parts.next()) else {
            return false;
        };
        if !is_two_digit_range(hour, 0, 23) || !is_two_digit_range(minute, 0, 59) {
            return false;
        }
    }

    let time = value.0;
    let mut parts = time.split(':');
    let (Some(hour), Some(minute)) = (parts.next(), parts.next()) else {
        return false;
    };
    if !is_two_digit_range(hour, 0, 23) || !is_two_digit_range(minute, 0, 59) {
        return false;
    }
    match parts.next() {
        Some(seconds) => {
            if parts.next().is_some() {
                return false;
            }
            let (seconds, fraction) = seconds.split_once('.').unwrap_or((seconds, ""));
            is_two_digit_range(seconds, 0, 59)
                && (fraction.is_empty() || fraction.chars().all(|ch| ch.is_ascii_digit()))
        }
        None => true,
    }
}

fn is_two_digit_range(value: &str, min: u8, max: u8) -> bool {
    value.len() == 2
        && value.chars().all(|ch| ch.is_ascii_digit())
        && value
            .parse::<u8>()
            .map(|number| (min..=max).contains(&number))
            .unwrap_or(false)
}
