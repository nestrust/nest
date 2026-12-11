use std::any::{Any, TypeId};
use std::sync::Arc;
pub type ContextArgument = Arc<dyn Any + Send + Sync>;
#[derive(Clone)]
pub struct ExecutionContextHost {
    args: Vec<ContextArgument>,
    constructorRef: Option<TypeId>,
    handler: Option<String>,
    contextType: String,
}
impl ExecutionContextHost {
    pub fn new(
        args: Vec<ContextArgument>,
        constructorRef: Option<TypeId>,
        handler: Option<String>,
    ) -> Self {
        Self {
            args,
            constructorRef,
            handler,
            contextType: "http".into(),
        }
    }
    pub fn setType(&mut self, kind: &str) {
        if !kind.is_empty() {
            self.contextType = kind.into();
        }
    }
    pub fn getType(&self) -> &str {
        &self.contextType
    }
    pub fn getClass(&self) -> Option<TypeId> {
        self.constructorRef
    }
    pub fn getHandler(&self) -> Option<&str> {
        self.handler.as_deref()
    }
    pub fn getArgs(&self) -> &[ContextArgument] {
        &self.args
    }
    pub fn getArgByIndex(&self, index: usize) -> Option<&ContextArgument> {
        self.args.get(index)
    }
    pub fn getTypedArg<T: Any + Send + Sync>(&self, index: usize) -> Option<Arc<T>> {
        self.args
            .get(index)
            .cloned()
            .and_then(|v| v.downcast().ok())
    }
    pub fn switchToRpc(&self) -> RpcArgumentsHost<'_> {
        RpcArgumentsHost(self)
    }
    pub fn switchToHttp(&self) -> HttpArgumentsHost<'_> {
        HttpArgumentsHost(self)
    }
    pub fn switchToWs(&self) -> WsArgumentsHost<'_> {
        WsArgumentsHost(self)
    }
}
pub struct RpcArgumentsHost<'a>(&'a ExecutionContextHost);
impl RpcArgumentsHost<'_> {
    pub fn getData(&self) -> Option<&ContextArgument> {
        self.0.getArgByIndex(0)
    }
    pub fn getContext(&self) -> Option<&ContextArgument> {
        self.0.getArgByIndex(1)
    }
}
pub struct HttpArgumentsHost<'a>(&'a ExecutionContextHost);
impl HttpArgumentsHost<'_> {
    pub fn getRequest(&self) -> Option<&ContextArgument> {
        self.0.getArgByIndex(0)
    }
    pub fn getResponse(&self) -> Option<&ContextArgument> {
        self.0.getArgByIndex(1)
    }
    pub fn request(&self) -> Option<Arc<super::http::HttpRequest>> {
        self.0.getTypedArg(0)
    }
    pub fn response(&self) -> Option<super::http::ResponseRef> {
        self.0.getTypedArg(1)
    }
    pub fn getNext(&self) -> Option<&ContextArgument> {
        self.0.getArgByIndex(2)
    }
}
pub struct WsArgumentsHost<'a>(&'a ExecutionContextHost);
impl WsArgumentsHost<'_> {
    pub fn getClient(&self) -> Option<&ContextArgument> {
        self.0.getArgByIndex(0)
    }
    pub fn getData(&self) -> Option<&ContextArgument> {
        self.0.getArgByIndex(1)
    }
    pub fn getPattern(&self) -> Option<&ContextArgument> {
        self.0.getArgs().last()
    }
}
