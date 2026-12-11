use super::{FileValidator, ParseFileOptions};
use crate::pipes::native_pipe::{NativePipe, TransformFuture, asHttpValue, native_pipe};
use crate::{HttpError, HttpValue, Instance, contracts::pipe::PipeArgumentMetadata};
use std::sync::Arc;

#[derive(Clone, Default)]
pub struct ParseFilePipe {
    options: ParseFileOptions,
}
impl ParseFilePipe {
    pub fn new(options: ParseFileOptions) -> Self {
        Self { options }
    }
    pub async fn transform(&self, mut value: HttpValue) -> Result<HttpValue, HttpError> {
        let missing = matches!(&value, HttpValue::Null)
            || matches!(&value, HttpValue::Array(files) if files.is_empty())
            || matches!(&value, HttpValue::Object(file) if file.is_empty());
        if missing {
            if self.options.fileIsRequired {
                return Err(self.options.pipe.error("File is required"));
            }
        } else if let HttpValue::Array(files) = &mut value {
            futures_util::future::try_join_all(files.iter_mut().map(|file| self.validate(file)))
                .await?;
        } else {
            self.validate(&mut value).await?;
        }
        Ok(value)
    }
    async fn validate(&self, value: &mut HttpValue) -> Result<(), HttpError> {
        if self.options.validators.is_empty() {
            return Ok(());
        }
        let HttpValue::Object(file) = value else {
            return Err(self.options.pipe.error("Invalid file"));
        };
        for validator in &self.options.validators {
            validator
                .validate(file)
                .await
                .map_err(|error| self.options.pipe.error(error))?;
        }
        Ok(())
    }
    pub fn getValidators(&self) -> &[Arc<dyn FileValidator>] {
        &self.options.validators
    }
}
impl NativePipe for ParseFilePipe {
    fn run(self: Arc<Self>, value: Instance, _: PipeArgumentMetadata) -> TransformFuture {
        Box::pin(async move {
            let file =
                asHttpValue(&value).ok_or_else(|| self.options.pipe.error("Invalid file"))?;
            Ok(Arc::new(self.transform(file).await?) as Instance)
        })
    }
}
native_pipe!(ParseFilePipe);
