//! Re-export for upstream `interfaces/request-context.interface.ts`.

pub type RequestContext<TData, TContext = crate::microservices::rpc::RpcContext> =
    crate::microservices::rpc::RequestContextHost<TData, TContext>;
