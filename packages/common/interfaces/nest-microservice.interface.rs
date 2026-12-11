use super::{ApplicationFuture, INestApplicationContext};
pub trait INestMicroservice: Send + Sync {
    type Context: INestApplicationContext;
    fn getApplicationContext(&self) -> &Self::Context;
    fn listen(&self) -> ApplicationFuture<'_, ()>;
    fn close(&self) -> ApplicationFuture<'_, ()>;
}
