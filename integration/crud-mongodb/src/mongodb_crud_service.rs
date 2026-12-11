use std::collections::BTreeSet;

use crud::{GetManyDefaultResponse, GetManyResult, PreparedCrudRequest, QuerySortOrder};
use futures_util::TryStreamExt;
use mongodb::{
    Collection,
    bson::{Bson, Document, doc, oid::ObjectId},
    options::ReturnDocument,
};
use serde_json::Value;

use crate::query;

pub type MongoCrudResult<T> = Result<T, MongoCrudError>;

#[derive(Debug, thiserror::Error)]
pub enum MongoCrudError {
    #[error("Bad request: {0}")]
    BadRequest(String),
    #[error("{0} not found")]
    NotFound(String),
    #[error(transparent)]
    Db(#[from] mongodb::error::Error),
}

impl MongoCrudError {
    pub(crate) fn bad_request(message: impl Into<String>) -> Self {
        Self::BadRequest(message.into())
    }
}

#[derive(Debug, Clone)]
pub struct MongoCrudMetadata {
    fields: BTreeSet<String>,
    object_ids: BTreeSet<String>,
    deleted_at: Option<String>,
}

impl MongoCrudMetadata {
    pub fn new(fields: impl IntoIterator<Item = impl Into<String>>) -> MongoCrudResult<Self> {
        let fields = fields
            .into_iter()
            .map(Into::into)
            .chain(["_id".to_owned()])
            .collect::<BTreeSet<_>>();
        if let Some(field) = fields.iter().find(|field| {
            !field.split('.').all(|part| {
                !part.is_empty()
                    && part
                        .bytes()
                        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
            })
        }) {
            return Err(MongoCrudError::bad_request(format!(
                "Invalid field name '{field}'"
            )));
        }
        Ok(Self {
            fields,
            object_ids: BTreeSet::from(["_id".to_owned()]),
            deleted_at: None,
        })
    }

    pub fn with_object_id(mut self, field: impl Into<String>) -> MongoCrudResult<Self> {
        let field = field.into();
        self.validate_field(&field)?;
        self.object_ids.insert(field);
        Ok(self)
    }

    pub fn with_soft_delete(mut self, field: impl Into<String>) -> MongoCrudResult<Self> {
        let field = field.into();
        self.validate_field(&field)?;
        if field == "_id" || field.contains('.') {
            return Err(MongoCrudError::bad_request("Invalid soft-delete field"));
        }
        self.deleted_at = Some(field);
        Ok(self)
    }

    pub(crate) fn validate_field(&self, field: &str) -> MongoCrudResult<()> {
        if !self.fields.contains(field) {
            return Err(MongoCrudError::bad_request(format!(
                "Unknown field '{field}'"
            )));
        }
        Ok(())
    }

    pub(crate) fn value(&self, field: &str, value: &Value) -> MongoCrudResult<Bson> {
        if self.object_ids.contains(field) && !value.is_null() {
            return value
                .as_str()
                .and_then(|value| ObjectId::parse_str(value).ok())
                .map(Bson::ObjectId)
                .ok_or_else(|| {
                    MongoCrudError::bad_request(format!("Invalid ObjectId for '{field}'"))
                });
        }
        Bson::try_from(value.clone())
            .map_err(|_| MongoCrudError::bad_request(format!("Invalid value for '{field}'")))
    }
}

#[derive(Clone)]
pub struct MongoCrudService {
    collection: Collection<Document>,
    metadata: MongoCrudMetadata,
}

impl MongoCrudService {
    pub fn new(collection: Collection<Document>, metadata: MongoCrudMetadata) -> Self {
        Self {
            collection,
            metadata,
        }
    }

    pub async fn get_many(
        &self,
        req: &PreparedCrudRequest,
    ) -> MongoCrudResult<GetManyResult<Document>> {
        let condition = self.condition(req, false)?;
        let requested = req.parsed.limit.map(|limit| limit as u64).or(req
            .options
            .query
            .limit
            .map(|limit| limit as u64));
        let max = req.options.query.max_limit.map(|limit| limit as u64);
        let take = requested
            .map(|limit| max.map_or(limit, |max| limit.min(max)))
            .or(max);
        let skip = req
            .parsed
            .page
            .zip(take)
            .map(|(page, take)| (page as u64).saturating_sub(1).saturating_mul(take))
            .or(req.parsed.offset.map(|offset| offset as u64))
            .unwrap_or(0);
        let paginate = req.options.query.always_paginate
            || (take.is_some() && (req.parsed.page.is_some() || req.parsed.offset.is_some()));
        let sort = self.sort(req)?;
        let projection = self.projection(req)?;

        if paginate {
            // One aggregation keeps the page and total on the same database view.
            let mut items = vec![doc! { "$sort": sort }];
            if skip != 0 {
                items.push(doc! { "$skip": to_i64(skip)? });
            }
            if let Some(take) = take {
                items.push(if take == 0 {
                    doc! { "$match": { "$expr": false } }
                } else {
                    doc! { "$limit": to_i64(take)? }
                });
            }
            if !projection.is_empty() {
                items.push(doc! { "$project": projection });
            }
            let page = self
                .collection
                .aggregate([
                    doc! { "$match": condition },
                    doc! { "$facet": { "items": items, "total": [{ "$count": "value" }] } },
                ])
                .await?
                .try_next()
                .await?
                .unwrap_or_default();
            let data = page
                .get_array("items")
                .into_iter()
                .flatten()
                .filter_map(Bson::as_document)
                .cloned()
                .collect::<Vec<_>>();
            let total = page
                .get_array("total")
                .ok()
                .and_then(|values| values.first())
                .and_then(Bson::as_document)
                .and_then(|doc| doc.get("value"))
                .and_then(|value| value.as_i64().or_else(|| value.as_i32().map(i64::from)))
                .unwrap_or(0) as usize;
            return Ok(GetManyResult::Page(page_info(
                data,
                total,
                take.unwrap_or(total as u64) as usize,
                skip as usize,
            )));
        }

        let data = if take == Some(0) {
            Vec::new()
        } else {
            let mut find = self.collection.find(condition).sort(sort).skip(skip);
            if let Some(take) = take {
                find = find.limit(to_i64(take)?);
            }
            if !projection.is_empty() {
                find = find.projection(projection);
            }
            find.await?.try_collect().await?
        };
        Ok(GetManyResult::List(data))
    }

    pub async fn get_one(&self, req: &PreparedCrudRequest) -> MongoCrudResult<Document> {
        let filter = self.condition(req, false)?;
        let mut find = self.collection.find_one(filter).sort(self.sort(req)?);
        let projection = self.projection(req)?;
        if !projection.is_empty() {
            find = find.projection(projection);
        }
        find.await?.ok_or_else(|| self.not_found())
    }

    pub async fn create_one(
        &self,
        req: &PreparedCrudRequest,
        dto: Document,
    ) -> MongoCrudResult<Document> {
        self.reject_joins(req)?;
        let mut document = self.payload(req, dto, true, false)?;
        self.assign_id(&mut document);
        self.collection.insert_one(&document).await?;
        Ok(document)
    }

    pub async fn create_many(
        &self,
        req: &PreparedCrudRequest,
        bulk: Vec<Document>,
    ) -> MongoCrudResult<Vec<Document>> {
        self.reject_joins(req)?;
        if bulk.is_empty() {
            return Err(MongoCrudError::bad_request("Empty data. Nothing to save."));
        }
        let mut documents = bulk
            .into_iter()
            .map(|dto| self.payload(req, dto, true, false))
            .collect::<MongoCrudResult<Vec<_>>>()?;
        for document in &mut documents {
            self.assign_id(document);
        }
        let mut session = self.collection.client().start_session().await?;
        session.start_transaction().await?;
        if let Err(error) = self
            .collection
            .insert_many(&documents)
            .session(&mut session)
            .await
        {
            let _ = session.abort_transaction().await;
            return Err(error.into());
        }
        session.commit_transaction().await?;
        Ok(documents)
    }

    pub async fn update_one(
        &self,
        req: &PreparedCrudRequest,
        dto: Document,
    ) -> MongoCrudResult<Document> {
        let filter = self.write_condition(req, false)?;
        let dto = self.payload(
            req,
            dto,
            !req.options.routes.update_one_base.allow_params_override,
            true,
        )?;
        self.collection
            .find_one_and_update(filter, doc! { "$set": dto })
            .return_document(ReturnDocument::After)
            .await?
            .ok_or_else(|| self.not_found())
    }

    pub async fn replace_one(
        &self,
        req: &PreparedCrudRequest,
        dto: Document,
    ) -> MongoCrudResult<Document> {
        let filter = self.write_condition(req, false)?;
        let allow_override = req.options.routes.replace_one_base.allow_params_override;
        let dto = self.payload(req, dto, !allow_override, true)?;
        let mut insert = self.get_param_filters(req)?;
        for key in dto.keys() {
            insert.remove(key);
        }
        self.collection
            .find_one_and_update(filter, doc! { "$set": dto, "$setOnInsert": insert })
            .upsert(true)
            .return_document(ReturnDocument::After)
            .await?
            .ok_or_else(|| self.not_found())
    }

    pub async fn delete_one(&self, req: &PreparedCrudRequest) -> MongoCrudResult<Option<Document>> {
        let filter = self.write_condition(req, false)?;
        let deleted = if req.options.query.soft_delete {
            let field = self.deleted_field()?;
            self.collection
                .find_one_and_update(filter, doc! { "$currentDate": { field: true } })
                .await?
        } else {
            self.collection.find_one_and_delete(filter).await?
        }
        .ok_or_else(|| self.not_found())?;
        Ok(req
            .options
            .routes
            .delete_one_base
            .return_deleted
            .then_some(deleted))
    }

    pub async fn recover_one(&self, req: &PreparedCrudRequest) -> MongoCrudResult<Document> {
        let field = self.deleted_field()?;
        self.collection
            .find_one_and_update(
                self.write_condition(req, true)?,
                doc! { "$unset": { field: "" } },
            )
            .return_document(ReturnDocument::After)
            .await?
            .ok_or_else(|| self.not_found())
    }

    pub fn get_param_filters(&self, req: &PreparedCrudRequest) -> MongoCrudResult<Document> {
        let mut values = Document::new();
        for filter in &req.parsed.paramsFilter {
            self.metadata.validate_field(&filter.field)?;
            if let Some(value) = &filter.value {
                values.insert(&filter.field, self.metadata.value(&filter.field, value)?);
            }
        }
        Ok(values)
    }

    fn assign_id(&self, document: &mut Document) {
        if !document.contains_key("_id") {
            document.insert("_id", ObjectId::new());
        }
    }

    fn condition(
        &self,
        req: &PreparedCrudRequest,
        with_deleted: bool,
    ) -> MongoCrudResult<Document> {
        self.reject_joins(req)?;
        let params = req
            .parsed
            .paramsFilter
            .iter()
            .map(|filter| query::search(&self.metadata, &filter.to_search()));
        let search = req
            .parsed
            .resolved_search()
            .map(|value| query::search(&self.metadata, &value));
        let mut filters = params.chain(search).collect::<MongoCrudResult<Vec<_>>>()?;
        if req.options.query.soft_delete && !with_deleted && req.parsed.includeDeleted != Some(1.0)
        {
            let field = self.deleted_field()?;
            filters.push(doc! { field: Bson::Null });
        }
        Ok(query::and(filters))
    }

    fn write_condition(
        &self,
        req: &PreparedCrudRequest,
        with_deleted: bool,
    ) -> MongoCrudResult<Document> {
        let params = self.get_param_filters(req)?;
        for (name, option) in &req.options.params {
            let field = option.resolved_field(name);
            if option.primary
                && !option.disabled
                && params.get(field).is_none_or(|value| *value == Bson::Null)
            {
                return Err(MongoCrudError::bad_request(format!(
                    "Missing primary parameter '{field}'"
                )));
            }
        }
        let has_client_filter = req
            .parsed
            .resolved_search()
            .map(|search| query::search(&self.metadata, &search))
            .transpose()?
            .is_some_and(|search| !search.is_empty());
        if params.is_empty() && !has_client_filter {
            return Err(MongoCrudError::bad_request(
                "A record filter is required for this write",
            ));
        }
        self.condition(req, with_deleted)
    }

    fn payload(
        &self,
        req: &PreparedCrudRequest,
        mut dto: Document,
        apply_params: bool,
        updating: bool,
    ) -> MongoCrudResult<Document> {
        if !updating && dto.is_empty() {
            return Err(MongoCrudError::bad_request("Empty data. Nothing to save."));
        }
        for key in dto.keys() {
            self.metadata.validate_field(key)?;
        }
        let params = self.get_param_filters(req)?;
        if apply_params {
            dto.extend(params.clone());
        }
        if let Some(value) = &req.parsed.authPersist {
            let auth = value.as_object().ok_or_else(|| {
                MongoCrudError::bad_request("CRUD auth persistence must be an object")
            })?;
            for (field, value) in auth {
                self.metadata.validate_field(field)?;
                dto.insert(field, self.metadata.value(field, value)?);
            }
        }
        if updating
            && let Some(id) = dto.remove("_id")
            && params.get("_id") != Some(&id)
        {
            return Err(MongoCrudError::bad_request(
                "MongoDB primary key cannot be updated",
            ));
        }
        Ok(dto)
    }

    fn reject_joins(&self, req: &PreparedCrudRequest) -> MongoCrudResult<()> {
        if !req.parsed.join.is_empty() || req.options.query.join.values().any(|join| join.eager) {
            return Err(MongoCrudError::bad_request(
                "MongoDB CRUD relation joins are not supported",
            ));
        }
        Ok(())
    }

    fn deleted_field(&self) -> MongoCrudResult<&str> {
        self.metadata
            .deleted_at
            .as_deref()
            .ok_or_else(|| MongoCrudError::bad_request("MongoDB soft delete field is required"))
    }

    fn sort(&self, req: &PreparedCrudRequest) -> MongoCrudResult<Document> {
        let mut sort = Document::new();
        if req.parsed.sort.is_empty() {
            for item in &req.options.query.sort {
                self.metadata.validate_field(&item.field)?;
                sort.insert(
                    &item.field,
                    if item.order == QuerySortOrder::Asc {
                        1
                    } else {
                        -1
                    },
                );
            }
        } else {
            for item in &req.parsed.sort {
                self.metadata.validate_field(&item.field)?;
                sort.insert(
                    &item.field,
                    if item.order == crud_request::QuerySortOperator::ASC {
                        1
                    } else {
                        -1
                    },
                );
            }
        }
        if !sort.contains_key("_id") {
            sort.insert("_id", 1);
        }
        Ok(sort)
    }

    fn projection(&self, req: &PreparedCrudRequest) -> MongoCrudResult<Document> {
        let options = &req.options.query;
        if req.parsed.fields.is_empty() && options.allow.is_none() && options.exclude.is_none() {
            return Ok(Document::new());
        }
        let fields = self.metadata.fields.iter().filter(|field| {
            options
                .allow
                .as_ref()
                .is_none_or(|allow| allow.contains(field))
                && options
                    .exclude
                    .as_ref()
                    .is_none_or(|exclude| !exclude.contains(field))
                && (req.parsed.fields.is_empty() || req.parsed.fields.contains(field))
        });
        let mut projection = doc! { "_id": 1 };
        for field in fields.chain(options.persist.iter().flatten()) {
            self.metadata.validate_field(field)?;
            projection.insert(field, 1);
        }
        Ok(projection)
    }

    fn not_found(&self) -> MongoCrudError {
        MongoCrudError::NotFound(self.collection.name().to_owned())
    }
}

fn to_i64(value: u64) -> MongoCrudResult<i64> {
    i64::try_from(value).map_err(|_| MongoCrudError::bad_request("Pagination value is too large"))
}

fn page_info(
    data: Vec<Document>,
    total: usize,
    limit: usize,
    offset: usize,
) -> GetManyDefaultResponse<Document> {
    GetManyDefaultResponse {
        count: data.len(),
        data,
        total,
        page: if limit == 0 { 1 } else { offset / limit + 1 },
        page_count: if limit == 0 || total == 0 {
            1
        } else {
            total.div_ceil(limit)
        },
    }
}
