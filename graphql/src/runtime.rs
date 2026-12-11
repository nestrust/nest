use async_graphql::{EmptyMutation, EmptySubscription, Object, Schema};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use globwalk::GlobWalkerBuilder;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use thiserror::Error;
use uuid::Uuid;

pub type GraphQLSchema = Schema<QueryRoot, EmptyMutation, EmptySubscription>;

#[derive(Default)]
pub struct QueryRoot;

#[Object]
impl QueryRoot {
    async fn _temp(&self) -> bool {
        true
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GqlModuleOptions {
    pub path: Option<String>,
    pub typeDefs: Vec<String>,
    pub typePaths: Vec<String>,
    pub autoSchemaFile: Option<String>,
    pub sortSchema: bool,
    pub debug: Option<bool>,
    pub introspection: Option<bool>,
    pub stopOnApplicationShutdown: bool,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GqlModuleAsyncOptions {
    pub imports: Vec<String>,
    pub inject: Vec<String>,
    pub options: GqlModuleOptions,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

#[async_trait]
pub trait GqlOptionsFactory: Send + Sync {
    async fn createGqlOptions(&self) -> GqlModuleOptions;
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProviderKind {
    Value,
    Class,
    Factory,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Provider {
    pub provide: String,
    pub kind: ProviderKind,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DynamicModule {
    pub module: String,
    pub imports: Vec<String>,
    pub providers: Vec<Provider>,
    pub exports: Vec<String>,
}

#[derive(Error, Debug)]
pub enum GraphQLError {
    #[error("missing GraphQL driver option")]
    MissingDriver,
    #[error("schema type path read failed: {0}")]
    TypePath(String),
}

pub type GraphQLResult<T> = Result<T, GraphQLError>;

#[async_trait]
pub trait AbstractGraphQLDriver: Send + Sync {
    async fn mergeDefaultOptions(&self, options: GqlModuleOptions) -> GqlModuleOptions {
        options
    }

    async fn generateSchema(&self, options: GqlModuleOptions) -> GraphQLResult<GraphQLSchema>;

    async fn start(&self, _options: GqlModuleOptions) -> GraphQLResult<()> {
        Ok(())
    }

    async fn stop(&self) -> GraphQLResult<()> {
        Ok(())
    }
}

#[derive(Clone, Debug)]
pub struct AsyncGraphQLDriver;

#[async_trait]
impl AbstractGraphQLDriver for AsyncGraphQLDriver {
    async fn generateSchema(&self, _options: GqlModuleOptions) -> GraphQLResult<GraphQLSchema> {
        Ok(Schema::build(QueryRoot, EmptyMutation, EmptySubscription).finish())
    }
}

#[derive(Clone, Default)]
pub struct GraphQLSchemaHost {
    pub schema: Option<GraphQLSchema>,
}

#[derive(Clone, Debug, Default)]
pub struct GraphQLTypesLoader;

impl GraphQLTypesLoader {
    pub async fn mergeTypesByPaths<I, S>(&self, paths: I) -> GraphQLResult<Vec<String>>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let mut out = Vec::new();
        for pattern in paths {
            let pattern = normalizeGlobPath(pattern.as_ref());
            if !pattern.contains('*') && !pattern.contains('?') {
                let path = PathBuf::from(&pattern);
                if path.is_file() {
                    let text = tokio::fs::read_to_string(&path).await.map_err(|err| {
                        GraphQLError::TypePath(format!("{}: {}", path.display(), err))
                    })?;
                    out.push(text);
                    continue;
                }
            }
            let walker = GlobWalkerBuilder::from_patterns(".", &[pattern.as_str()])
                .build()
                .map_err(|err| GraphQLError::TypePath(err.to_string()))?;
            for entry in walker
                .filter_map(Result::ok)
                .filter(|e| e.file_type().is_file())
            {
                let path: PathBuf = entry.path().into();
                let text = tokio::fs::read_to_string(&path).await.map_err(|err| {
                    GraphQLError::TypePath(format!("{}: {}", path.display(), err))
                })?;
                out.push(text);
            }
        }
        Ok(out)
    }
}

#[derive(Clone, Debug, Default)]
pub struct GraphQLFactory;

impl GraphQLFactory {
    pub async fn generateSchema<T>(&self, options: T) -> GraphQLResult<GraphQLSchema>
    where
        T: Into<GqlModuleOptions>,
    {
        AsyncGraphQLDriver.generateSchema(options.into()).await
    }
}

pub struct GraphQLModule<D: AbstractGraphQLDriver = AsyncGraphQLDriver> {
    pub completeOptions: Option<GqlModuleOptions>,
    pub driver: D,
    pub typesLoader: GraphQLTypesLoader,
    pub schemaHost: GraphQLSchemaHost,
}

impl GraphQLModule<AsyncGraphQLDriver> {
    pub fn forRoot(options: GqlModuleOptions) -> DynamicModule {
        DynamicModule {
            module: "GraphQLModule".to_string(),
            providers: vec![
                Provider {
                    provide: "GRAPHQL_MODULE_OPTIONS".to_string(),
                    kind: ProviderKind::Value,
                },
                Provider {
                    provide: "AbstractGraphQLDriver".to_string(),
                    kind: ProviderKind::Class,
                },
            ],
            ..DynamicModule::default()
        }
        .with_options(options)
    }
}

impl DynamicModule {
    fn with_options(self, _options: GqlModuleOptions) -> Self {
        self
    }
}

impl<D: AbstractGraphQLDriver> GraphQLModule<D> {
    pub fn new(driver: D, options: GqlModuleOptions) -> Self {
        Self {
            completeOptions: Some(options),
            driver,
            typesLoader: GraphQLTypesLoader,
            schemaHost: GraphQLSchemaHost::default(),
        }
    }

    pub async fn onModuleInit(&mut self) -> GraphQLResult<()> {
        let options = self
            .completeOptions
            .clone()
            .unwrap_or_else(GqlModuleOptions::default);
        let options = self.driver.mergeDefaultOptions(options).await;
        let mut type_defs = self
            .typesLoader
            .mergeTypesByPaths(options.typePaths.clone())
            .await?;
        type_defs.extend(options.typeDefs.clone());
        let schema = self
            .driver
            .generateSchema(GqlModuleOptions {
                typeDefs: type_defs,
                ..options.clone()
            })
            .await?;
        self.schemaHost.schema = Some(schema);
        self.completeOptions = Some(options);
        Ok(())
    }

    pub async fn onModuleDestroy(&self) -> GraphQLResult<()> {
        if !self
            .completeOptions
            .as_ref()
            .map(|o| o.stopOnApplicationShutdown)
            .unwrap_or(false)
        {
            self.driver.stop().await?;
        }
        Ok(())
    }

    pub async fn onApplicationShutdown(&self) -> GraphQLResult<()> {
        if self
            .completeOptions
            .as_ref()
            .map(|o| o.stopOnApplicationShutdown)
            .unwrap_or(false)
        {
            self.driver.stop().await?;
        }
        Ok(())
    }
}

pub fn extend(mut left: Vec<String>, right: Vec<String>) -> Vec<String> {
    left.extend(right);
    left
}

pub fn generateString() -> String {
    Uuid::new_v4().to_string()
}

pub fn normalizeRoutePath(path: &str) -> String {
    let mut normalized = path.replace('\\', "/");
    if !normalized.is_empty() && !normalized.starts_with('/') {
        normalized = format!("/{normalized}");
    }
    if normalized.len() > 1 && normalized.ends_with('/') {
        normalized.pop();
    }
    normalized
}

pub fn normalizeGlobPath(path: &str) -> String {
    path.replace('\\', "/")
}

pub fn GraphQLISODateTime(value: DateTime<Utc>) -> String {
    value.to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

pub fn GraphQLTimestamp(value: DateTime<Utc>) -> i64 {
    value.timestamp_millis()
}

pub fn isSchemaFile(path: impl AsRef<Path>) -> bool {
    path.as_ref()
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| matches!(ext, "graphql" | "gql"))
        .unwrap_or(false)
}
