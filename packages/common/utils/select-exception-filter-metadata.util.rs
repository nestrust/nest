use crate::{HttpError, contracts::exception_filter::SelectedExceptionFilter};
pub fn selectExceptionFilterMetadata<'a>(
    filters: &'a [SelectedExceptionFilter],
    error: &HttpError,
) -> Option<&'a SelectedExceptionFilter> {
    filters.iter().find(|filter| filter.selector.matches(error))
}
