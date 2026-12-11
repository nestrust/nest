use mongoose_nest::{Schema, SchemaFactory, TypeMetadataStorage, Virtual, VirtualOptions};

#[test]
fn virtual_sub_path_matches_upstream_name_joining() {
    TypeMetadataStorage().clear();

    Virtual(
        "User",
        "profile",
        Some(VirtualOptions {
            subPath: Some("avatar".into()),
            get: true,
            ..Default::default()
        }),
    );
    Schema("User", None);

    let schema = SchemaFactory::createForClass("User");
    assert_eq!(schema.virtuals, vec!["profile.avatar"]);
}
