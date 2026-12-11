use chrono::{TimeZone, Utc};
use graphql_nest::utils::generate_token_util::generateString;
use graphql_nest::utils::normalize_resolver_args::normalizeResolverArgs;
use graphql_nest::utils::normalize_route_path_util::normalizeRoutePath;
use graphql_nest::{GraphQLISODateTime, GraphQLTimestamp, GraphQLTypesLoader};
use serde_json::json;

#[test]
fn normalize_route_path_adds_starting_slash_and_strips_trailing_slash() {
    assert_eq!(normalizeRoutePath("graphql"), "/graphql");
    assert_eq!(normalizeRoutePath("/graphql/"), "/graphql");
    assert_eq!(normalizeRoutePath("/"), "/");
}

#[test]
fn generate_string_returns_uuid_like_token() {
    let token = generateString();
    assert_eq!(token.len(), 36);
    assert_eq!(token.chars().filter(|c| *c == '-').count(), 4);
}

#[test]
fn normalize_reference_resolver_args_inserts_missing_args_slot() {
    let args = vec![json!("root"), json!("ctx"), json!("info")];
    let normalized = normalizeResolverArgs(args);
    assert_eq!(
        normalized,
        vec![json!("root"), json!(null), json!("ctx"), json!("info")]
    );
}

#[test]
fn normalize_regular_resolver_args_keeps_existing_args_slot() {
    let args = vec![json!("root"), json!({"id": 1}), json!("ctx"), json!("info")];
    assert_eq!(normalizeResolverArgs(args.clone()), args);
}

#[test]
fn date_scalars_match_upstream_shape() {
    let value = Utc.with_ymd_and_hms(2019, 12, 3, 9, 54, 33).unwrap();
    assert_eq!(GraphQLTimestamp(value), 1_575_366_873_000);
    assert_eq!(GraphQLISODateTime(value), "2019-12-03T09:54:33.000Z");
}

#[tokio::test]
async fn graphql_types_loader_reads_schema_files_by_glob() {
    let dir = tempfile::tempdir().unwrap();
    let schema_path = dir.path().join("schema.graphql");
    tokio::fs::write(&schema_path, "type Query { hello: String }")
        .await
        .unwrap();

    let pattern = schema_path.to_string_lossy().replace('\\', "/");
    let loaded = GraphQLTypesLoader::default()
        .mergeTypesByPaths([pattern])
        .await
        .unwrap();

    assert_eq!(loaded, vec!["type Query { hello: String }"]);
}
