//! Port map for upstream `lib/jwt.errors.ts`.

use thiserror::Error;

#[derive(Debug, Clone, Error, PartialEq, Eq)]
#[error("secretOrKeyProvider returned an async secret for a sync JwtService method")]
pub struct WrongSecretProviderError;

#[derive(Debug, Error)]
pub enum JwtServiceError {
    #[error(transparent)]
    WrongSecretProvider(#[from] WrongSecretProviderError),
    #[error("missing secret, privateKey, or publicKey")]
    MissingSecret,
    #[error("payload as string is not allowed with the following sign options: {0}")]
    PayloadStringWithSignOptions(String),
    #[error(transparent)]
    JsonWebToken(#[from] jsonwebtoken::errors::Error),
    #[error(transparent)]
    SerdeJson(#[from] serde_json::Error),
}
