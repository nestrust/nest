use mongoose_nest::{
    ModelDefinition, MongooseModule, PropOptions, createMongooseProviders,
    factories::MongooseSchema, interfaces::DiscriminatorOptions,
};

#[test]
fn feature_providers_emit_discriminators_before_base_model() {
    let base_schema = MongooseSchema::default();
    let click = DiscriminatorOptions {
        name: "ClickLinkEvent".into(),
        schema: base_schema.clone(),
        value: Some("click".into()),
    };
    let model = ModelDefinition {
        name: "Event".into(),
        schema: base_schema,
        collection: Some("events".into()),
        discriminators: vec![click],
    };

    let providers = createMongooseProviders(None, vec![model.clone()]);
    assert_eq!(providers[0].provide, "ClickLinkEventModel");
    assert_eq!(providers[0].inject, vec!["EventModel"]);
    assert_eq!(providers[1].provide, "EventModel");

    let module = MongooseModule::forFeature(vec![model], None);
    assert_eq!(module.providers, module.exports);
}

#[test]
fn prop_options_array_maps_nested_types() {
    let option = PropOptions::Array(vec![PropOptions::Type("String".into())]);
    let value = mongoose_nest::DefinitionsFactory::inspectTypeDefinition(option);
    assert_eq!(value[0]["type"], "String");
}
