//! Cookie-signature compatible HMAC-SHA256 using RustCrypto and base64.
//! No OpenSSL FFI, custom cryptography, or disabled verification fallback.
use base64::{Engine as _, engine::general_purpose::STANDARD_NO_PAD};
use hmac::{Hmac, Mac};
use sha2::Sha256;
use std::sync::Arc;

pub const SIGNED_COOKIE_PREFIX: &str = "s:";
#[derive(Clone)]
pub enum CookieSecrets {
    Single(String),
    Multiple(Vec<String>),
}
impl From<String> for CookieSecrets {
    fn from(secret: String) -> Self {
        Self::Single(secret)
    }
}
impl From<&str> for CookieSecrets {
    fn from(secret: &str) -> Self {
        Self::Single(secret.to_owned())
    }
}
impl From<Vec<String>> for CookieSecrets {
    fn from(secrets: Vec<String>) -> Self {
        Self::Multiple(secrets)
    }
}
#[derive(Clone)]
pub struct CookieOptions {
    pub secret: CookieSecrets,
}
#[derive(Clone)]
pub struct CookieSigner {
    // Never derive Debug: do not disclose secrets in errors or logs.
    secrets: Arc<[String]>,
}
impl CookieSigner {
    pub fn new(secret: impl Into<CookieSecrets>) -> Result<Self, String> {
        let secrets = match secret.into() {
            CookieSecrets::Single(secret) => vec![secret],
            CookieSecrets::Multiple(secrets) => secrets,
        };
        if secrets.is_empty() || secrets.iter().any(|s| s.is_empty()) {
            return Err("The \"cookies.secret\" option must be a non-empty string or a non-empty array of non-empty strings.".into());
        }
        Ok(Self {
            secrets: secrets.into(),
        })
    }
    pub fn sign(&self, value: &str) -> Result<String, String> {
        Ok(format!(
            "{SIGNED_COOKIE_PREFIX}{value}.{}",
            self.digest(value, &self.secrets[0])?
        ))
    }
    pub fn unsign(&self, input: &str) -> Result<Option<String>, String> {
        let signed = input.strip_prefix(SIGNED_COOKIE_PREFIX).unwrap_or(input);
        let Some((value, signature)) = signed.rsplit_once('.') else {
            return Ok(None);
        };
        // SHA-256 base64 without padding always has 43 bytes. The length is
        // public; all rotation secrets are checked for well-formed lengths.
        if signature.len() != 43 {
            return Ok(None);
        }
        let Ok(decoded) = STANDARD_NO_PAD.decode(signature) else {
            return Ok(None);
        };
        // Enforce canonical base64. Upstream compares the exact encoded text.
        if decoded.len() != 32 || STANDARD_NO_PAD.encode(&decoded) != signature {
            return Ok(None);
        }
        let mut valid = false;
        for secret in self.secrets.iter() {
            let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes())
                .map_err(|_| "cookie HMAC key initialization failed".to_owned())?;
            mac.update(value.as_bytes());
            // RustCrypto performs constant-time MAC verification. Do not use
            // `any` or short circuit: verify against every rotation secret.
            valid |= mac.verify_slice(&decoded).is_ok();
        }
        Ok(valid.then(|| value.to_owned()))
    }
    fn digest(&self, value: &str, secret: &str) -> Result<String, String> {
        let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes())
            .map_err(|_| "cookie HMAC key initialization failed".to_owned())?;
        mac.update(value.as_bytes());
        Ok(STANDARD_NO_PAD.encode(mac.finalize().into_bytes()))
    }
}
