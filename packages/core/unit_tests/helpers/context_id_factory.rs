use crate::helpers::context_id_factory::*;
use crate::injector::instance_wrapper::{HostComponentInfo, InjectionToken};
use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, Mutex},
    thread,
};
#[test]
fn creates_unique_contexts() {
    let ids = Mutex::new(HashSet::new());
    thread::scope(|scope| {
        for _ in 0..8 {
            let ids = &ids;
            scope.spawn(move || {
                for _ in 0..100 {
                    assert!(ids.lock().unwrap().insert(createContextId().id));
                }
            });
        }
    });
    assert_eq!(ids.into_inner().unwrap().len(), 800);
}
#[test]
fn strategy_and_existing_request_context() {
    struct Strategy(crate::injector::instance_wrapper::ContextId);
    impl ContextIdStrategy for Strategy {
        fn attach(
            &self,
            _: &crate::injector::instance_wrapper::ContextId,
            _: &RequestContext,
        ) -> Option<Resolver> {
            let parent = self.0.clone();
            Some(Resolver::WithPayload(ContextIdResolver {
                payload: Arc::new(7u32),
                resolve: Arc::new(move |_| parent.clone()),
            }))
        }
    }
    let parent = ContextIdFactory::create();
    ContextIdFactory::apply(Arc::new(Strategy(parent.clone())));
    let mut req = RequestContext {
        value: Arc::new(()),
        context_id: None,
        nested_context_ids: HashMap::new(),
    };
    let ctx = ContextIdFactory::getByRequestDefault(Some(&req));
    assert_eq!(*ctx.payload().unwrap().downcast::<u32>().unwrap(), 7);
    assert_eq!(
        ctx.getParent(&HostComponentInfo {
            token: InjectionToken::named("x"),
            isTreeDurable: true
        })
        .unwrap(),
        parent
    );
    req.nested_context_ids.insert("raw".into(), ctx.clone());
    assert_eq!(ContextIdFactory::getByRequestDefault(Some(&req)), ctx);
    req.context_id = Some(parent.clone());
    assert_eq!(ContextIdFactory::getByRequestDefault(Some(&req)), parent);
    ContextIdFactory::clear_strategy();
}
