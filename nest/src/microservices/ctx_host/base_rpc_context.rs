//! Source: nestjs-upstream/packages/microservices/ctx-host/base-rpc.context.ts.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RpcContext<T = String> {
    pub args: Vec<T>,
    pub context_type: &'static str,
}

impl<T> RpcContext<T> {
    pub fn new(args: Vec<T>) -> Self {
        Self {
            args,
            context_type: "rpc",
        }
    }

    pub fn len(&self) -> usize {
        self.args.len()
    }

    pub fn is_empty(&self) -> bool {
        self.args.is_empty()
    }

    pub fn payload(&self) -> Option<&T> {
        self.args.first()
    }

    pub fn transport_context(&self) -> Option<&T> {
        self.args.get(1)
    }

    pub fn grpc_call(&self) -> Option<&T> {
        self.args.get(2)
    }
}
