//! Port map for upstream `lib/pipes/is-object-id.pipe.ts`.

use mongodb::bson::oid::ObjectId;

use crate::pipes::parse_object_id_pipe::ObjectIdPipeError;

pub struct IsObjectIdPipe;

impl IsObjectIdPipe {
    pub fn transform(value: &str) -> Result<String, ObjectIdPipeError> {
        ObjectId::parse_str(value).map_err(|_| ObjectIdPipeError {
            value: value.to_string(),
        })?;
        Ok(value.to_string())
    }
}
