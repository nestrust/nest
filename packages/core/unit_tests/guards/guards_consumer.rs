use crate::{
    guards::guards_consumer::{Guard, GuardsConsumer},
    unit_tests::support::executor::block_on,
};
use std::sync::{Arc, Mutex};
#[test]
fn ordered_guards_short_circuit_and_context() {
    let order = Arc::new(Mutex::new(vec![]));
    let guards: Vec<Guard> = (0..3)
        .map(|i| {
            let order = order.clone();
            Arc::new(
                move |context: crate::helpers::execution_context_host::ExecutionContextHost| {
                    let order = order.clone();
                    Box::pin(async move {
                        assert_eq!(context.getType(), "rpc");
                        order.lock().unwrap().push(i);
                        Ok(i == 0)
                    }) as crate::guards::guards_consumer::GuardFuture
                },
            ) as Guard
        })
        .collect();
    assert!(
        !block_on(GuardsConsumer.tryActivate(&guards, vec![], None, None, Some("rpc"))).unwrap()
    );
    assert_eq!(*order.lock().unwrap(), [0, 1]);
    assert!(block_on(GuardsConsumer.tryActivate(&[], vec![], None, None, None)).unwrap());
}
#[test]
fn guard_propagates_error() {
    let g: Guard = Arc::new(|_| Box::pin(async { Err("denied".into()) }));
    assert_eq!(
        block_on(GuardsConsumer.tryActivate(&[g], vec![], None, None, None)),
        Err("denied".into())
    );
}
