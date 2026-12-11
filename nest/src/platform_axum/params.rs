//! Axum extractors that mirror Nest custom route param decorators.

use std::marker::PhantomData;

use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};

pub trait HeaderName {
    const NAME: &'static str;
}

pub trait CookieName {
    const NAME: &'static str;
}

pub struct HeaderParam<N: HeaderName>(pub Option<String>, pub PhantomData<N>);
pub struct RequiredHeaderParam<N: HeaderName>(pub String, pub PhantomData<N>);
pub struct CookieParam<N: CookieName>(pub Option<String>, pub PhantomData<N>);
pub struct RequiredCookieParam<N: CookieName>(pub String, pub PhantomData<N>);
pub struct UserAgent(pub String);
pub struct RealIp(pub String);

impl<N, S> FromRequestParts<S> for HeaderParam<N>
where
    N: HeaderName + Send + Sync,
    S: Send + Sync,
{
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        Ok(Self(header_value(parts, N::NAME), PhantomData))
    }
}

impl<N, S> FromRequestParts<S> for RequiredHeaderParam<N>
where
    N: HeaderName + Send + Sync,
    S: Send + Sync,
{
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        header_value(parts, N::NAME)
            .map(|value| Self(value, PhantomData))
            .ok_or_else(|| missing_header(N::NAME))
    }
}

impl<N, S> FromRequestParts<S> for CookieParam<N>
where
    N: CookieName + Send + Sync,
    S: Send + Sync,
{
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        Ok(Self(cookie_value(parts, N::NAME), PhantomData))
    }
}

impl<N, S> FromRequestParts<S> for RequiredCookieParam<N>
where
    N: CookieName + Send + Sync,
    S: Send + Sync,
{
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        cookie_value(parts, N::NAME)
            .map(|value| Self(value, PhantomData))
            .ok_or_else(|| missing_cookie(N::NAME))
    }
}

impl<S> FromRequestParts<S> for UserAgent
where
    S: Send + Sync,
{
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        Ok(Self(
            header_value(parts, "user-agent").unwrap_or_else(|| "unknown".to_owned()),
        ))
    }
}

impl<S> FromRequestParts<S> for RealIp
where
    S: Send + Sync,
{
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        Ok(Self(
            header_value(parts, "x-real-ip")
                .or_else(|| header_value(parts, "x-forwarded-for"))
                .unwrap_or_else(|| "127.0.0.1".to_owned()),
        ))
    }
}

pub type RefreshToken<N> = CookieParam<N>;

pub struct AccessToken(pub String);
pub struct RequiredBearerToken(pub String);

impl<S> FromRequestParts<S> for AccessToken
where
    S: Send + Sync,
{
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let RequiredBearerToken(token) =
            RequiredBearerToken::from_request_parts(parts, state).await?;
        Ok(Self(token))
    }
}

impl<S> FromRequestParts<S> for RequiredBearerToken
where
    S: Send + Sync,
{
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        parts
            .headers
            .get(header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.strip_prefix("Bearer "))
            .map(|token| Self(token.to_owned()))
            .ok_or_else(|| (StatusCode::UNAUTHORIZED, "missing bearer token").into_response())
    }
}

fn header_value(parts: &Parts, name: &str) -> Option<String> {
    parts
        .headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .map(ToOwned::to_owned)
}

fn cookie_value(parts: &Parts, name: &str) -> Option<String> {
    let cookie = parts.headers.get(header::COOKIE)?.to_str().ok()?;
    cookie.split(';').find_map(|part| {
        let (key, value) = part.trim().split_once('=')?;
        (key == name).then(|| value.to_owned())
    })
}

fn missing_header(name: &str) -> Response {
    (StatusCode::BAD_REQUEST, format!("missing header {name}")).into_response()
}

fn missing_cookie(name: &str) -> Response {
    (StatusCode::BAD_REQUEST, format!("missing cookie {name}")).into_response()
}
