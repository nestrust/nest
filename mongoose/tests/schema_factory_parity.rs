use mongoose_nest::{
    Prop, PropOptions, Schema, SchemaFactory, TypeMetadataStorage, Virtual, VirtualOptions,
};
use serde_json::json;

#[test]
fn schema_factory_uses_registered_props_and_virtuals() {
    TypeMetadataStorage().clear();

    Prop("Cat", "name", Some(PropOptions::Type("String".into()))).unwrap();
    Prop(
        "Cat",
        "age",
        Some(PropOptions::Definition(json!({ "type": "Number" }))),
    )
    .unwrap();
    Virtual(
        "Cat",
        "displayName",
        Some(VirtualOptions {
            get: true,
            ..Default::default()
        }),
    );
    Schema("Cat", None);

    let schema = SchemaFactory::createForClass("Cat");
    assert!(schema.definition.contains_key("name"));
    assert!(schema.definition.contains_key("age"));
    assert_eq!(schema.virtuals, vec!["displayName"]);
}
