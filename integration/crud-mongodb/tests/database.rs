use std::sync::Arc;

use crud::{
    CrudActions, CrudOptions, CrudRequestInterceptor, GetManyResult, MergedCrudOptions,
    ModelOptions, ParamOption, PreparedCrudRequest, QueryMap,
};
use crud_mongodb::{MongoCrudError, MongoCrudMetadata, MongoCrudService};
use mongodb::{
    Client,
    bson::{Document, doc, oid::ObjectId},
};
use serde_json::json;

fn request(
    options: &MergedCrudOptions,
    id: Option<ObjectId>,
    action: CrudActions,
    query: &[(&str, &[&str])],
    tenant: i32,
) -> PreparedCrudRequest {
    let query = query
        .iter()
        .map(|(key, values)| {
            (
                (*key).to_owned(),
                values.iter().copied().map(str::to_owned).collect(),
            )
        })
        .collect::<QueryMap>();
    let params = id.map(|id| [("id".to_owned(), id.to_hex())].into_iter().collect());
    CrudRequestInterceptor::prepare(
        &query,
        params.as_ref(),
        options,
        action,
        Some(&json!({"tenant":tenant})),
    )
    .unwrap()
}

#[test]
fn metadata_checks_configured_fields() {
    assert!(MongoCrudMetadata::new(["$bad-key"]).is_err());
    assert!(
        MongoCrudMetadata::new(["tenant"])
            .unwrap()
            .with_soft_delete("missing")
            .is_err()
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "uses the MongoDB replica set started by scripts/Test-CrudDatabases.ps1"]
async fn mongo_crud() {
    let url = std::env::var("CRUD_TEST_MONGO").unwrap();
    let db = Client::with_uri_str(url)
        .await
        .unwrap()
        .database("crud_test");
    let collection = db.collection::<Document>("orders");
    let metadata = MongoCrudMetadata::new(["tenant", "name", "qty", "deleted_at"])
        .unwrap()
        .with_soft_delete("deleted_at")
        .unwrap();
    let service = MongoCrudService::new(collection.clone(), metadata);
    let mut options: MergedCrudOptions = CrudOptions::new(ModelOptions::new("order")).into();
    options.params.insert(
        "id".to_owned(),
        ParamOption {
            field: Some("_id".into()),
            primary: true,
            ..ParamOption::default()
        },
    );
    options.query.soft_delete = true;
    options.query.max_limit = Some(4);
    options.routes.delete_one_base.return_deleted = true;
    options.auth.filter = Some(Arc::new(|actor| Some(json!({ "tenant": actor["tenant"] }))));
    options.auth.persist = Some(Arc::new(|actor| json!({ "tenant": actor["tenant"] })));

    let create = request(&options, None, CrudActions::CreateOne, &[], 1);
    let item = service
        .create_one(&create, doc! {"name": "Alpha", "qty": 8, "tenant": 9})
        .await
        .unwrap();
    assert_eq!(
        item.get_i32("tenant")
            .or_else(|_| item.get_i64("tenant").map(|value| value as i32)),
        Ok(1)
    );
    let id = item.get_object_id("_id").unwrap();
    let one = request(&options, Some(id), CrudActions::ReadOne, &[], 1);
    let other = request(&options, Some(id), CrudActions::ReadOne, &[], 2);
    assert!(matches!(
        service.get_one(&other).await,
        Err(MongoCrudError::NotFound(_))
    ));
    service
        .create_many(
            &create,
            vec![
                doc! { "name": "beta", "qty": 3 },
                doc! { "name": "Gamma", "qty": 15 },
            ],
        )
        .await
        .unwrap();
    let rolled_back = ObjectId::new();
    assert!(matches!(
        service
            .create_many(
                &create,
                vec![
                    doc! { "_id": rolled_back, "name": "rolled-back" },
                    doc! { "_id": id, "name": "duplicate" }
                ]
            )
            .await,
        Err(MongoCrudError::Db(_))
    ));
    assert!(
        collection
            .find_one(doc! {"_id": rolled_back})
            .await
            .unwrap()
            .is_none()
    );

    let search = request(
        &options,
        None,
        CrudActions::ReadAll,
        &[
            ("filter", &["name||$eqL||ALPHA"]),
            ("or", &["qty||$in||15"]),
            ("sort", &["qty,DESC"]),
            ("fields", &["name"]),
            ("page", &["1"]),
            ("limit", &["1"]),
        ],
        1,
    );
    let GetManyResult::Page(page) = service.get_many(&search).await.unwrap() else {
        panic!("expected a page");
    };
    assert_eq!(page.total, 2);
    assert_eq!(page.page_count, 2);
    assert_eq!(page.data[0].get_str("name"), Ok("Gamma"));
    assert!(!page.data[0].contains_key("qty"));
    let not_a_join = request(
        &options,
        None,
        CrudActions::ReadAll,
        &[("join", &["items"])],
        1,
    );
    assert!(matches!(
        service.get_many(&not_a_join).await,
        Err(MongoCrudError::BadRequest(_))
    ));
    let wrong_search = request(
        &options,
        None,
        CrudActions::ReadAll,
        &[("s", &[r#"{"unknown":1}"#])],
        1,
    );
    assert!(matches!(
        service.get_many(&wrong_search).await,
        Err(MongoCrudError::BadRequest(_))
    ));

    assert_eq!(
        service
            .update_one(&one, doc! {"qty": 10})
            .await
            .unwrap()
            .get_i32("qty"),
        Ok(10)
    );
    assert!(matches!(
        service.update_one(&other, doc! {"qty": 11}).await,
        Err(MongoCrudError::NotFound(_))
    ));
    let replacement_id = ObjectId::new();
    let replacement = request(
        &options,
        Some(replacement_id),
        CrudActions::ReplaceOne,
        &[],
        1,
    );
    assert_eq!(
        service
            .replace_one(&replacement, doc! {"name": "replace", "qty": 1})
            .await
            .unwrap()
            .get_object_id("_id"),
        Ok(replacement_id)
    );
    assert_eq!(
        service
            .delete_one(&one)
            .await
            .unwrap()
            .unwrap()
            .get_object_id("_id"),
        Ok(id)
    );
    assert!(matches!(
        service.get_one(&one).await,
        Err(MongoCrudError::NotFound(_))
    ));
    let include_deleted = request(
        &options,
        Some(id),
        CrudActions::ReadOne,
        &[("includeDeleted", &["1"])],
        1,
    );
    assert!(
        service
            .get_one(&include_deleted)
            .await
            .unwrap()
            .contains_key("deleted_at")
    );
    assert!(
        !service
            .recover_one(&one)
            .await
            .unwrap()
            .contains_key("deleted_at")
    );

    let mut tasks = tokio::task::JoinSet::new();
    for qty in 20..28 {
        let service = service.clone();
        let req = create.clone();
        tasks.spawn(async move {
            service
                .create_one(&req, doc! {"name": format!("parallel-{qty}"), "qty": qty})
                .await
                .unwrap()
                .get_object_id("_id")
                .unwrap()
        });
    }
    let mut ids = std::collections::BTreeSet::new();
    while let Some(id) = tasks.join_next().await {
        assert!(ids.insert(id.unwrap()));
    }
    assert_eq!(ids.len(), 8);
}
