use crate::services::reflector_service::*;
use std::{collections::BTreeMap, sync::Arc};
struct A;
struct B;
#[test]
fn metadata_transform_inheritance_and_precedence() {
    let reflector = Reflector::new();
    let a = MetadataTarget::class::<A>();
    let b = MetadataTarget::class::<B>();
    let d = Reflector::createDecorator(CreateDecoratorOptions {
        key: Some("role".into()),
        transform: Some(Arc::new(|x| match x {
            MetadataValue::String(s) => MetadataValue::String(s.to_uppercase()),
            other => other,
        })),
    });
    d.apply(
        &reflector,
        a.clone(),
        Some(MetadataValue::String("admin".into())),
    );
    reflector.setParent(b.clone(), a.clone());
    assert_eq!(
        reflector.get("role", &b),
        Some(MetadataValue::String("ADMIN".into()))
    );
    d.apply(
        &reflector,
        b.clone(),
        Some(MetadataValue::String("staff".into())),
    );
    assert_eq!(
        reflector.getAllAndOverride("role", &[b.clone(), a.clone()]),
        Some(MetadataValue::String("STAFF".into()))
    );
    assert_eq!(
        reflector.getAllAndMerge("role", &[b.clone(), a.clone()]),
        MetadataValue::Array(vec![
            MetadataValue::String("STAFF".into()),
            MetadataValue::String("ADMIN".into())
        ])
    );
    reflector.set(
        "config",
        a.clone(),
        MetadataValue::Object(BTreeMap::from([
            ("a".into(), MetadataValue::Bool(true)),
            ("shared".into(), MetadataValue::Bool(false)),
        ])),
    );
    reflector.set(
        "config",
        b.clone(),
        MetadataValue::Object(BTreeMap::from([(
            "shared".into(),
            MetadataValue::Bool(true),
        )])),
    );
    assert_eq!(
        reflector.getAllAndMerge("config", &[a, b]),
        MetadataValue::Object(BTreeMap::from([
            ("a".into(), MetadataValue::Bool(true)),
            ("shared".into(), MetadataValue::Bool(true))
        ]))
    );
}
