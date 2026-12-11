//! Source: nestjs-upstream/packages/microservices/enums/rpc-paramtype.enum.ts.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RpcParamtype {
    Payload = 3,
    Context = 6,
    GrpcCall = 9,
}
