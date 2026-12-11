use crate::injector::helpers::provider_classifier::*;
use crate::injector::instance_wrapper::{InjectionToken, Metatype, Provider, Scope};
use std::{any::TypeId, sync::Arc};
#[test]
fn provider_variants() {
    let c = Provider::Class {
        metatype: Metatype::Class {
            type_id: TypeId::of::<u8>(),
            prototype: None,
        },
        scope: Scope::DEFAULT,
        durable: None,
    };
    let v = Provider::Value(Arc::new(()));
    let f = Provider::Factory { inject: vec![] };
    let e = Provider::Existing(InjectionToken::named("v"));
    assert!(isClassProvider(&c));
    assert!(isValueProvider(&v));
    assert!(isFactoryProvider(&f));
    assert!(!isFactoryProvider(&e));
    assert!(!isClassProvider(&v));
    assert!(!isValueProvider(&c));
}

#[test]
fn classifier_is_exhaustive_including_false_null_like_and_empty_values() {
    let class = Provider::Class {
        metatype: Metatype::Class {
            type_id: TypeId::of::<u8>(),
            prototype: None,
        },
        scope: Scope::DEFAULT,
        durable: None,
    };
    let cases = [
        (class, [true, false, false]),
        (Provider::Factory { inject: vec![] }, [false, false, true]),
        (
            Provider::Existing(InjectionToken::named("alias")),
            [false, false, false],
        ),
        (Provider::Value(Arc::new(false)), [false, true, false]),
        (Provider::Value(Arc::new(None::<u8>)), [false, true, false]),
        (
            Provider::Value(Arc::new(String::new())),
            [false, true, false],
        ),
        (Provider::Value(Arc::new(0_u32)), [false, true, false]),
    ];
    for (provider, expected) in cases {
        assert_eq!(
            [
                isClassProvider(&provider),
                isValueProvider(&provider),
                isFactoryProvider(&provider)
            ],
            expected
        );
    }
}
