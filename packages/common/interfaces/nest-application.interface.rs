use super::{ApplicationFuture, INestApplicationContext};
use std::net::SocketAddr;
pub trait INestApplication: Send + Sync {
    type Context: INestApplicationContext;
    fn getApplicationContext(&self) -> &Self::Context;
    fn init(&self) -> ApplicationFuture<'_, ()>;
    fn listen(&self, port: u16) -> ApplicationFuture<'_, SocketAddr>;
    fn close(&self) -> ApplicationFuture<'_, ()>;
}
