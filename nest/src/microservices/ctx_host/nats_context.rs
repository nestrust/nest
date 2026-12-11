//! Source: nestjs-upstream/packages/microservices/ctx-host/nats.context.ts.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NatsContext<Headers> {
    args: (String, Headers),
}

impl<Headers> NatsContext<Headers> {
    pub fn new(subject: impl Into<String>, headers: Headers) -> Self {
        Self {
            args: (subject.into(), headers),
        }
    }

    pub fn get_subject(&self) -> &str {
        &self.args.0
    }

    pub fn get_headers(&self) -> &Headers {
        &self.args.1
    }

    pub fn get_args(&self) -> &(String, Headers) {
        &self.args
    }
}
