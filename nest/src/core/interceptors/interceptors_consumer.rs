//! Source: nestjs-upstream/packages/core/interceptors/interceptors-consumer.ts.

use crate::core::helpers::ExecutionContextHost;

pub trait NestInterceptor {
    fn intercept(
        &self,
        _context: &ExecutionContextHost,
        next: &mut dyn FnMut() -> String,
    ) -> String {
        next()
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct InterceptorsConsumer;

impl InterceptorsConsumer {
    pub fn intercept(
        &self,
        interceptors: &[&dyn NestInterceptor],
        context: &ExecutionContextHost,
        handler: impl FnOnce() -> String,
    ) -> String {
        let mut handler = Some(handler);
        run_interceptor_chain(interceptors, context, &mut || handler.take().unwrap()())
    }
}

fn run_interceptor_chain(
    interceptors: &[&dyn NestInterceptor],
    context: &ExecutionContextHost,
    handler: &mut dyn FnMut() -> String,
) -> String {
    let Some((first, rest)) = interceptors.split_first() else {
        return handler();
    };

    first.intercept(context, &mut || {
        run_interceptor_chain(rest, context, handler)
    })
}
