//! Source: nestjs-upstream/packages/websockets/interfaces/server-and-event-streams-host.interface.ts.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Subject<T> {
    events: Vec<T>,
}

impl<T> Default for Subject<T> {
    fn default() -> Self {
        Self { events: Vec::new() }
    }
}

impl<T> Subject<T> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn next(&mut self, value: T) {
        self.events.push(value);
    }

    pub fn events(&self) -> &[T] {
        &self.events
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplaySubject<T> {
    buffer: Vec<T>,
}

impl<T> Default for ReplaySubject<T> {
    fn default() -> Self {
        Self { buffer: Vec::new() }
    }
}

impl<T> ReplaySubject<T> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn next(&mut self, value: T) {
        self.buffer.push(value);
    }

    pub fn values(&self) -> &[T] {
        &self.buffer
    }

    pub fn last(&self) -> Option<&T> {
        self.buffer.last()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerAndEventStreamsHost<TServer, TEvent = String> {
    pub server: TServer,
    pub init: ReplaySubject<TServer>,
    pub connection: Subject<TEvent>,
    pub disconnect: Subject<TEvent>,
}
