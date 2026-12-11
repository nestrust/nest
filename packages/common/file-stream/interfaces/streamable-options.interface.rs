#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct StreamableFileOptions {
    pub r#type: Option<String>,
    pub disposition: Vec<String>,
    pub length: Option<u64>,
}
