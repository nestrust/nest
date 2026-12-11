use crate::HttpError;
use crate::{HttpStatus, exceptions::*};
pub type ErrorHttpStatusCode = HttpStatus;

pub fn httpErrorByCode(
    status: ErrorHttpStatusCode,
    response: impl Into<HttpExceptionResponse>,
) -> HttpError {
    let response = response.into();
    match status {
        HttpStatus::BAD_GATEWAY => BadGatewayException::new(response).into(),
        HttpStatus::BAD_REQUEST => BadRequestException::new(response).into(),
        HttpStatus::CONFLICT => ConflictException::new(response).into(),
        HttpStatus::FORBIDDEN => ForbiddenException::new(response).into(),
        HttpStatus::GATEWAY_TIMEOUT => GatewayTimeoutException::new(response).into(),
        HttpStatus::GONE => GoneException::new(response).into(),
        HttpStatus::HTTP_VERSION_NOT_SUPPORTED => {
            HttpVersionNotSupportedException::new(response).into()
        }
        HttpStatus::I_AM_A_TEAPOT => ImATeapotException::new(response).into(),
        HttpStatus::INTERNAL_SERVER_ERROR => InternalServerErrorException::new(response).into(),
        HttpStatus::METHOD_NOT_ALLOWED => MethodNotAllowedException::new(response).into(),
        HttpStatus::MISDIRECTED => MisdirectedException::new(response).into(),
        HttpStatus::NOT_ACCEPTABLE => NotAcceptableException::new(response).into(),
        HttpStatus::NOT_FOUND => NotFoundException::new(response).into(),
        HttpStatus::NOT_IMPLEMENTED => NotImplementedException::new(response).into(),
        HttpStatus::PAYLOAD_TOO_LARGE => PayloadTooLargeException::new(response).into(),
        HttpStatus::PRECONDITION_FAILED => PreconditionFailedException::new(response).into(),
        HttpStatus::REQUEST_TIMEOUT => RequestTimeoutException::new(response).into(),
        HttpStatus::SERVICE_UNAVAILABLE => ServiceUnavailableException::new(response).into(),
        HttpStatus::UNAUTHORIZED => UnauthorizedException::new(response).into(),
        HttpStatus::UNPROCESSABLE_ENTITY => UnprocessableEntityException::new(response).into(),
        HttpStatus::UNSUPPORTED_MEDIA_TYPE => UnsupportedMediaTypeException::new(response).into(),
        status => HttpException::new(response, status).into(),
    }
}
