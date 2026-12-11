use async_graphql::{EmptyMutation, EmptySubscription, Object, Schema};
use nest_core::{
    injector::instance_wrapper::InjectionToken,
    interfaces::module_definition_interface::{ModuleDefinition, ModuleMetadata},
};
use nest_p2_adapters::{
    ElasticsearchModule, GraphQLModule, MongooseModule, SequelizeModule,
    elasticsearch_nest::{ElasticsearchModuleOptions, ElasticsearchService},
    get_graphql_token, get_mongoose_connection_token, get_mongoose_model_token,
    get_sequelize_token, mongodb,
    mongoose_nest::{MongooseConnection, MongooseModuleFactoryOptions},
    sea_orm::{ConnectionTrait, DatabaseBackend, DatabaseConnection, Statement},
    sequelize::SequelizeModuleOptions,
};
use serde_json::json;
use std::sync::Arc;

#[derive(Default)]
struct App;

struct Query;

#[Object]
impl Query {
    async fn order_count(&self) -> u32 {
        3
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "requires PostgreSQL, MongoDB and Elasticsearch from the P2 Docker runner"]
async fn native_core_adapters_use_real_database_and_search_servers() {
    let pg = std::env::var("P2_POSTGRES_URL").unwrap();
    let mongo = std::env::var("P2_MONGO_URL").unwrap();
    let endpoint = std::env::var("P2_ELASTIC_URL").unwrap();
    let mut root = ModuleMetadata::new::<App>("LegacyAdaptersOnCore");
    let (relational, document) = tokio::join!(
        SequelizeModule::for_root(
            SequelizeModuleOptions {
                uri: Some(pg),
                name: Some("orders".into()),
                synchronize: false,
                retry_attempts: 2,
                ..Default::default()
            },
            None
        ),
        MongooseModule::for_root(&mongo, MongooseModuleFactoryOptions::default()),
    );
    root.imports.extend([
        relational.unwrap(),
        document.unwrap(),
        ElasticsearchModule::register(ElasticsearchModuleOptions::new(endpoint)).unwrap(),
        GraphQLModule::for_root(None, Schema::new(Query, EmptyMutation, EmptySubscription)),
    ]);
    let app = nest_core::NestFactory::createApplicationContext(
        &ModuleDefinition::static_module(root),
        Default::default(),
    )
    .await
    .unwrap();
    let db = get::<DatabaseConnection>(&app, get_sequelize_token(Some("orders")));
    let answer = db
        .query_one(Statement::from_string(
            DatabaseBackend::Postgres,
            "SELECT 42 AS answer",
        ))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(answer.try_get_by_index::<i32>(0).unwrap(), 42);

    let mongo = get::<MongooseConnection>(&app, get_mongoose_connection_token(None));
    let database = mongo.database("p2").unwrap();
    let collection = database.collection::<mongodb::bson::Document>("orders");
    let module = MongooseModule::for_feature("Orders", None, collection);
    let model_context =
        nest_core::NestFactory::createApplicationContext(&module, Default::default())
            .await
            .unwrap();
    let model = get::<mongodb::Collection<mongodb::bson::Document>>(
        &model_context,
        get_mongoose_model_token("Orders", None),
    );
    model
        .insert_one(mongodb::bson::doc! {"order":42,"item":"desk"})
        .await
        .unwrap();
    let stored = model
        .find_one(mongodb::bson::doc! {"order":42})
        .await
        .unwrap()
        .unwrap();
    assert_eq!(stored.get_str("item").unwrap(), "desk");
    model_context.close(None).await.unwrap();
    drop(model);

    let search = get::<ElasticsearchService>(&app, InjectionToken::of::<ElasticsearchService>());
    let written = search
        .client()
        .index(elasticsearch::IndexParts::IndexId("p2_orders", "42"))
        .refresh(elasticsearch::params::Refresh::True)
        .body(json!({"item":"desk"}))
        .send()
        .await
        .unwrap();
    assert!(written.status_code().is_success());
    let records = search
        .client()
        .search(elasticsearch::SearchParts::Index(&["p2_orders"]))
        .body(json!({"query":{"match":{"item":"desk"}}}))
        .send()
        .await
        .unwrap()
        .json::<serde_json::Value>()
        .await
        .unwrap();
    assert_eq!(records["hits"]["hits"][0]["_id"], "42");

    let schema =
        get::<Schema<Query, EmptyMutation, EmptySubscription>>(&app, get_graphql_token(None));
    let result = schema.execute("{ orderCount }").await;
    assert!(result.errors.is_empty());
    assert_eq!(result.data.into_json().unwrap(), json!({"orderCount":3}));
    app.close(None).await.unwrap();
}

fn get<T: Send + Sync + 'static>(
    app: &nest_core::NestApplicationContext,
    token: InjectionToken,
) -> Arc<T> {
    app.get(&token, None)
        .unwrap()
        .one()
        .unwrap()
        .downcast::<T>()
        .expect("expected typed provider")
}
