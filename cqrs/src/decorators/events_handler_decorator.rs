#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventHandlerMetadata {
    pub event_ids: Vec<String>,
    pub handler_name: String,
}

pub fn events_handler(
    event_ids: impl IntoIterator<Item = impl Into<String>>,
    handler_name: impl Into<String>,
) -> EventHandlerMetadata {
    EventHandlerMetadata {
        event_ids: event_ids.into_iter().map(Into::into).collect(),
        handler_name: handler_name.into(),
    }
}
