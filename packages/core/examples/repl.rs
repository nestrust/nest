//! Example native command shell; no JS interpreter or extra package.
#![allow(non_snake_case)] // NestJS API naming
use nest_core::interfaces::module_definition_interface::NativeModule;
use nest_core::repl::{ReplOptions, repl};
use nest_core::{Injectable, Module};
use std::future::Future;
use std::pin::pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
struct ThreadWake(std::thread::Thread);
impl Wake for ThreadWake {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}
fn block_on<F: Future>(future: F) -> F::Output {
    let waker = Waker::from(Arc::new(ThreadWake(std::thread::current())));
    let mut cx = Context::from_waker(&waker);
    let mut f = pin!(future);
    loop {
        match f.as_mut().poll(&mut cx) {
            Poll::Ready(v) => return v,
            Poll::Pending => std::thread::park(),
        }
    }
}
#[derive(Default)]
struct DemoService;
#[Injectable]
impl DemoService {
    pub fn findAll(&self) -> Vec<&'static str> {
        vec!["Nest Rust"]
    }
}
#[derive(Default)]
#[Module(providers=[DemoService])]
struct AppModule;
fn main() -> Result<(), String> {
    let service = DemoService;
    assert_eq!(service.findAll(), vec!["Nest Rust"]);
    let mut server = block_on(repl(&AppModule::definition(), ReplOptions::default()))?;
    server.run(std::io::stdin().lock(), std::io::stdout().lock())
}
