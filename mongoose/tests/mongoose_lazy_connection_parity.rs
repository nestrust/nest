use mongoose_nest::{MongooseCoreModule, MongooseModuleOptions};

#[tokio::test]
async fn lazy_connection_does_not_create_client_immediately() {
    let options = MongooseModuleOptions {
        lazyConnection: Some(true),
        ..Default::default()
    };
    let connection =
        MongooseCoreModule::createMongooseConnection("mongodb://localhost:27017/test", options)
            .await
            .unwrap();
    assert!(connection.client.is_none());
}
