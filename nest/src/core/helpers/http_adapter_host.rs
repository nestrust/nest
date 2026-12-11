//! Source: nestjs-upstream/packages/core/helpers/http-adapter-host.ts.

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HttpAdapterHost<T = String> {
    http_adapter: Option<T>,
    listening: bool,
    listen_emitted: bool,
    init_emitted: bool,
}

/// Historical upstream test file name for `HttpAdapterHost`.
pub type ApplicationRefHost<T = String> = HttpAdapterHost<T>;

impl<T> HttpAdapterHost<T> {
    pub fn new() -> Self {
        Self {
            http_adapter: None,
            listening: false,
            listen_emitted: false,
            init_emitted: false,
        }
    }

    pub fn set_http_adapter(&mut self, http_adapter: T) {
        self.http_adapter = Some(http_adapter);
        self.init_emitted = true;
    }

    pub fn http_adapter(&self) -> Option<&T> {
        self.http_adapter.as_ref()
    }

    pub fn set_listening(&mut self, listening: bool) {
        self.listening = listening;
        if listening {
            self.listen_emitted = true;
        }
    }

    pub fn listening(&self) -> bool {
        self.listening
    }

    pub fn listen_emitted(&self) -> bool {
        self.listen_emitted
    }

    pub fn init_emitted(&self) -> bool {
        self.init_emitted
    }
}
