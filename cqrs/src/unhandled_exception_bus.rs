use crate::interfaces::UnhandledExceptionInfo;

#[derive(Debug, Default)]
pub struct UnhandledExceptionBus<Cause, Exception> {
    published: Vec<UnhandledExceptionInfo<Cause, Exception>>,
}

impl<Cause, Exception> UnhandledExceptionBus<Cause, Exception> {
    pub fn new() -> Self {
        Self {
            published: Vec::new(),
        }
    }

    pub fn publish(&mut self, info: UnhandledExceptionInfo<Cause, Exception>) {
        self.published.push(info);
    }

    pub fn published(&self) -> &[UnhandledExceptionInfo<Cause, Exception>] {
        &self.published
    }
}
