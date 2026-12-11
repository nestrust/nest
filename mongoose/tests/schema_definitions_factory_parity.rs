use mongoose_nest::{DefinitionsFactory, Prop, PropOptions, Schema, TypeMetadataStorage};

#[test]
fn definitions_factory_returns_registered_definition() {
    TypeMetadataStorage().clear();

    Prop("Event", "kind", Some(PropOptions::Type("String".into()))).unwrap();
    Schema("Event", None);

    let definition = DefinitionsFactory::createForClass("Event");
    assert_eq!(definition["kind"]["type"], "String");
}

#[test]
fn prop_without_type_matches_cannot_determine_type_error() {
    TypeMetadataStorage().clear();

    let error = Prop("Cat", "ambiguous", None).unwrap_err();
    assert!(error.to_string().contains("Cannot determine a type"));
    assert!(error.to_string().contains("Cat.ambiguous"));
}
