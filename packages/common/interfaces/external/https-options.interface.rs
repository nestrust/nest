#[derive(Clone, Debug, Default)]
pub struct HttpsOptions {
    pub key: Vec<u8>,
    pub cert: Vec<u8>,
    pub ca: Vec<Vec<u8>>,
    pub passphrase: Option<String>,
}
