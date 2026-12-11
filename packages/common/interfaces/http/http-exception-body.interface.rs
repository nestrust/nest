use crate::HttpValue;
pub type HttpExceptionBodyMessage = HttpValue;
#[derive(Clone, Debug, PartialEq)]
pub struct HttpExceptionBody {
    pub statusCode: u16,
    pub message: HttpExceptionBodyMessage,
    pub error: Option<String>,
    pub errorCode: Option<String>,
}
