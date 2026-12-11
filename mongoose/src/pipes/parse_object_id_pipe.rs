//! Port map for upstream `lib/pipes/parse-object-id.pipe.ts`.

use mongodb::bson::oid::ObjectId;

#[derive(Debug, Clone, thiserror::Error, PartialEq, Eq)]
#[error("Invalid ObjectId: '{value}' is not a valid MongoDB ObjectId")]
pub struct ObjectIdPipeError {
    pub value: String,
}

pub struct ParseObjectIdPipe;

impl ParseObjectIdPipe {
    pub fn transform(value: &str) -> Result<ObjectId, ObjectIdPipeError> {
        ObjectId::parse_str(value).map_err(|_| ObjectIdPipeError {
            value: value.to_string(),
        })
    }
}
