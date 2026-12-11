use crate::{
    injector::instance_wrapper::Instance,
    pipes::{RouteParamtypes, pipes_consumer::*},
    unit_tests::support::executor::block_on,
};
use std::sync::Arc;
fn metadata() -> ArgumentMetadata {
    ArgumentMetadata {
        metatype: None,
        r#type: RouteParamtypes::Body,
        data: Some("n".into()),
        schema: None,
    }
}
#[test]
fn transforms_sequentially_and_awaits_input() {
    let add: PipeTransform = Arc::new(|v, m| {
        Box::pin(async move {
            assert_eq!(m.r#type, "body");
            assert_eq!(m.data.as_deref(), Some("n"));
            Ok(Arc::new(*v.downcast::<i32>().unwrap() + 2) as Instance)
        })
    });
    let multiply: PipeTransform = Arc::new(|v, _| {
        Box::pin(async move { Ok(Arc::new(*v.downcast::<i32>().unwrap() * 3) as Instance) })
    });
    let result = block_on(PipesConsumer::default().applyDeferred(
        Box::pin(async { Ok(Arc::new(4i32) as Instance) }),
        metadata(),
        &[add, multiply],
    ))
    .unwrap();
    assert_eq!(*result.downcast::<i32>().unwrap(), 18);
}
#[test]
fn stops_on_transform_error() {
    let fail: PipeTransform = Arc::new(|_, _| Box::pin(async { Err("invalid".into()) }));
    let never: PipeTransform = Arc::new(|_, _| panic!("must not execute"));
    assert_eq!(
        block_on(PipesConsumer::default().apply(Arc::new(0i32), metadata(), &[fail, never]))
            .err()
            .unwrap(),
        "invalid"
    );
}
