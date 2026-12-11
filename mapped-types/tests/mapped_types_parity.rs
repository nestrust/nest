use mapped_types::{
    IntersectionType, MappedField, MappedType, OmitType, PartialType, PartialTypeOptions, PickType,
    TransformationKind, ValidationRule,
};
use serde_json::{Map, Value, json};

fn create_user_dto() -> MappedType {
    MappedType::new("CreateUserDto")
        .with_field(MappedField::new("login").with_initializer("defaultLogin"))
        .with_field(MappedField::new("password"))
        .with_validation("password", ValidationRule::IsString)
        .with_transformation("password", TransformationKind::Expose)
        .with_transformation(
            "password",
            TransformationKind::TransformSuffix("_transformed".into()),
        )
}

#[test]
fn partial_type_inherits_validation_transformer_metadata_and_initializers() {
    let update = PartialType(&create_user_dto(), PartialTypeOptions::default());

    let validation_keys = update
        .validation_metadata
        .iter()
        .map(|metadata| metadata.property_name.as_str())
        .collect::<Vec<_>>();
    assert_eq!(validation_keys, ["password", "password"]);
    assert_eq!(update.name, "PartialCreateUserDto");
    assert_eq!(update.default_instance()["login"], json!("defaultLogin"));

    let mut instance = Map::new();
    instance.insert("password".to_owned(), json!("secret"));
    assert_eq!(
        update.instance_to_instance(&instance)["password"],
        json!("secret_transformed")
    );

    instance.insert("password".to_owned(), Value::Null);
    assert!(update.validate(&instance).is_empty());
}

#[test]
fn partial_type_skip_null_false_uses_validate_if_defined() {
    let update = PartialType(
        &create_user_dto(),
        PartialTypeOptions {
            skip_null_properties: Some(false),
        },
    );

    let mut instance = Map::new();
    instance.insert("password".to_owned(), Value::Null);
    let errors = update.validate(&instance);
    assert_eq!(errors.len(), 1);
    assert_eq!(
        errors[0].constraints["isString"],
        "password must be a string"
    );
}

#[test]
fn pick_type_inherits_only_selected_properties() {
    let source = MappedType::new("CreateUserDto")
        .with_field(MappedField::new("login").with_initializer("defaultLogin"))
        .with_field(MappedField::new("password"))
        .with_validation("login", ValidationRule::MinLength(10))
        .with_validation("password", ValidationRule::MinLength(10))
        .with_transformation(
            "login",
            TransformationKind::TransformSuffix("_transformed".into()),
        );

    let update = PickType(&source, &["login"]);

    assert!(update.fields.contains_key("login"));
    assert!(!update.fields.contains_key("password"));
    assert_eq!(update.validation_metadata.len(), 1);
    assert_eq!(update.validation_metadata[0].property_name, "login");
    assert_eq!(update.default_instance()["login"], json!("defaultLogin"));
}

#[test]
fn omit_type_excludes_selected_properties() {
    let source = MappedType::new("CreateUserDto")
        .with_field(MappedField::new("login"))
        .with_field(MappedField::new("password").with_initializer("defaultPassword"))
        .with_validation("login", ValidationRule::MinLength(10))
        .with_validation("password", ValidationRule::MinLength(10));

    let update = OmitType(&source, &["login"]);

    assert!(!update.fields.contains_key("login"));
    assert!(update.fields.contains_key("password"));
    assert_eq!(update.validation_metadata.len(), 1);
    assert_eq!(update.validation_metadata[0].property_name, "password");
    assert_eq!(
        update.default_instance()["password"],
        json!("defaultPassword")
    );
}

#[test]
fn intersection_type_inherits_all_metadata_and_initializers() {
    let class_a = MappedType::new("ClassA")
        .with_field(MappedField::new("login").with_initializer("defaultLoginWithMin10Chars"))
        .with_field(MappedField::new("password"))
        .with_validation("login", ValidationRule::MinLength(10))
        .with_validation("password", ValidationRule::MinLength(10))
        .with_transformation(
            "password",
            TransformationKind::TransformSuffix("_transformed".into()),
        );
    let class_b = MappedType::new("ClassB")
        .with_field(MappedField::new("firstName").with_initializer("defaultFirst"))
        .with_field(MappedField::new("lastName"))
        .with_validation("firstName", ValidationRule::IsString)
        .with_validation("lastName", ValidationRule::MinLength(5))
        .with_transformation(
            "lastName",
            TransformationKind::TransformSuffix("_transformed".into()),
        );

    let update = IntersectionType(&[class_a, class_b]);

    assert_eq!(update.name, "IntersectionClassAClassB");
    let validation_keys = update
        .validation_metadata
        .iter()
        .map(|metadata| metadata.property_name.as_str())
        .collect::<Vec<_>>();
    assert_eq!(
        validation_keys,
        ["login", "password", "firstName", "lastName"]
    );
    assert_eq!(
        update.default_instance()["login"],
        json!("defaultLoginWithMin10Chars")
    );
    assert_eq!(
        update.default_instance()["firstName"],
        json!("defaultFirst")
    );
}
