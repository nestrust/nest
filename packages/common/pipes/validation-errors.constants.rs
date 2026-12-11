pub const DEFAULT_MAX_ERROR_MESSAGES_LENGTH: usize = 1_000_000;
pub const OMITTED_ERRORS_MESSAGE: &str = "Further validation errors were omitted";

pub fn resolveMaxErrorMessagesLength(value: Option<usize>) -> usize {
    value.unwrap_or(DEFAULT_MAX_ERROR_MESSAGES_LENGTH)
}

pub(crate) fn limitMessages(
    messages: impl IntoIterator<Item = String>,
    limit: Option<usize>,
) -> Vec<String> {
    let mut remaining = resolveMaxErrorMessagesLength(limit);
    let mut output = Vec::new();
    for message in messages {
        if remaining == 0 {
            output.push(OMITTED_ERRORS_MESSAGE.into());
            break;
        }
        remaining = remaining.saturating_sub(message.encode_utf16().count());
        output.push(message);
    }
    output
}
