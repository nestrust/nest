//! Port map for upstream `lib/interfaces/jwt-module-options.interface.ts`.

use jsonwebtoken::{Algorithm, Validation};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum JwtSecretRequestType {
    SIGN,
    VERIFY,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum GetSecretKeyResult {
    Secret(Vec<u8>),
    PrivateKey(Vec<u8>),
    PublicKey(Vec<u8>),
}

impl GetSecretKeyResult {
    pub fn secret(value: impl Into<Vec<u8>>) -> Self {
        Self::Secret(value.into())
    }

    pub fn private_key(value: impl Into<Vec<u8>>) -> Self {
        Self::PrivateKey(value.into())
    }

    pub fn public_key(value: impl Into<Vec<u8>>) -> Self {
        Self::PublicKey(value.into())
    }

    pub fn bytes(&self) -> &[u8] {
        match self {
            Self::Secret(value) | Self::PrivateKey(value) | Self::PublicKey(value) => value,
        }
    }
}

impl From<&str> for GetSecretKeyResult {
    fn from(value: &str) -> Self {
        Self::Secret(value.as_bytes().to_vec())
    }
}

impl From<String> for GetSecretKeyResult {
    fn from(value: String) -> Self {
        Self::Secret(value.into_bytes())
    }
}

impl From<Vec<u8>> for GetSecretKeyResult {
    fn from(value: Vec<u8>) -> Self {
        Self::Secret(value)
    }
}

pub type SecretOrKeyProvider =
    fn(JwtSecretRequestType, &serde_json::Value, Option<&JwtRuntimeOptions>) -> GetSecretKeyResult;

pub trait JwtOptionsFactory {
    fn createJwtOptions(&self) -> JwtModuleOptions;
}

#[derive(Debug, Clone, Default)]
pub struct JwtModuleOptions {
    pub global: bool,
    pub signOptions: Option<JwtSignOptions>,
    pub secret: Option<GetSecretKeyResult>,
    pub publicKey: Option<GetSecretKeyResult>,
    pub privateKey: Option<GetSecretKeyResult>,
    pub secretOrPrivateKey: Option<GetSecretKeyResult>,
    pub secretOrKeyProvider: Option<SecretOrKeyProvider>,
    pub verifyOptions: Option<JwtVerifyOptions>,
}

#[derive(Debug, Clone, Default)]
pub struct JwtModuleAsyncOptions {
    pub imports: Vec<String>,
    pub global: bool,
    pub use_existing: Option<String>,
    pub use_class: Option<String>,
    pub use_factory: bool,
    pub inject: Vec<String>,
    pub extra_providers: Vec<String>,
    pub options: Option<JwtModuleOptions>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JwtSignOptions {
    pub algorithm: Algorithm,
    pub key_id: Option<String>,
    pub typ: Option<String>,
    pub content_type: Option<String>,
    pub secret: Option<GetSecretKeyResult>,
    pub privateKey: Option<GetSecretKeyResult>,
    pub expiresIn: Option<u64>,
    pub notBefore: Option<u64>,
    pub audience: Option<serde_json::Value>,
    pub issuer: Option<String>,
    pub subject: Option<String>,
    pub jwtid: Option<String>,
}

impl Default for JwtSignOptions {
    fn default() -> Self {
        Self {
            algorithm: Algorithm::HS256,
            key_id: None,
            typ: Some("JWT".to_string()),
            content_type: None,
            secret: None,
            privateKey: None,
            expiresIn: None,
            notBefore: None,
            audience: None,
            issuer: None,
            subject: None,
            jwtid: None,
        }
    }
}

impl JwtSignOptions {
    pub fn option_keys(&self) -> Vec<&'static str> {
        let mut keys = Vec::new();
        if self.key_id.is_some() {
            keys.push("keyid");
        }
        if self.typ.as_deref().is_some_and(|typ| typ != "JWT") {
            keys.push("typ");
        }
        if self.content_type.is_some() {
            keys.push("contentType");
        }
        if self.expiresIn.is_some() {
            keys.push("expiresIn");
        }
        if self.notBefore.is_some() {
            keys.push("notBefore");
        }
        if self.audience.is_some() {
            keys.push("audience");
        }
        if self.issuer.is_some() {
            keys.push("issuer");
        }
        if self.subject.is_some() {
            keys.push("subject");
        }
        if self.jwtid.is_some() {
            keys.push("jwtid");
        }
        keys
    }
}

#[derive(Debug, Clone)]
pub struct JwtVerifyOptions {
    pub validation: Validation,
    pub secret: Option<GetSecretKeyResult>,
    pub publicKey: Option<GetSecretKeyResult>,
}

impl Default for JwtVerifyOptions {
    fn default() -> Self {
        Self {
            validation: default_validation(Algorithm::HS256),
            secret: None,
            publicKey: None,
        }
    }
}

pub fn default_validation(algorithm: Algorithm) -> Validation {
    let mut validation = Validation::new(algorithm);
    validation.set_required_spec_claims::<&str>(&[]);
    validation
}

#[derive(Debug, Clone)]
pub enum JwtRuntimeOptions {
    Sign(JwtSignOptions),
    Verify(JwtVerifyOptions),
}
