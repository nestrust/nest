use mongoose_nest::{
    DEFAULT_DB_CONNECTION, MongooseModule, MongooseModuleOptions, getConnectionToken,
    getModelToken,
    pipes::{IsObjectIdPipe, ParseObjectIdPipe},
};

#[test]
fn upstream_token_helpers_match_nest_mongoose() {
    assert_eq!(getConnectionToken(None), DEFAULT_DB_CONNECTION);
    assert_eq!(getConnectionToken(Some("cats")), "catsConnection");
    assert_eq!(getModelToken("Cat", None), "CatModel");
    assert_eq!(
        getModelToken("Cat", Some("cats")),
        "catsConnection/CatModel"
    );
}

#[test]
fn for_root_imports_core_module_like_upstream() {
    let module = MongooseModule::forRoot(
        "mongodb://localhost:27017/test",
        MongooseModuleOptions::default(),
    );
    assert_eq!(module.module, "MongooseModule");
    assert_eq!(module.imports, vec!["MongooseCoreModule"]);
}

#[test]
fn object_id_pipes_match_upstream_validation_shape() {
    let id = "507f1f77bcf86cd799439011";
    assert_eq!(ParseObjectIdPipe::transform(id).unwrap().to_hex(), id);
    assert_eq!(IsObjectIdPipe::transform(id).unwrap(), id);
    assert!(ParseObjectIdPipe::transform("not-an-object-id").is_err());
}
