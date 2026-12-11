use super::{
    cookie_signer::CookieSigner,
    parse_cookie_header::{CookieRecord, parseCookieHeader},
};
use crate::adapters::{HttpRequest, HttpValue};
use std::collections::BTreeMap;
fn getParsedCookieHeader(req: &HttpRequest) -> &CookieRecord {
    req.parsedCookies.get_or_init(|| {
        let lines = req
            .headerValues("cookie")
            .map(String::as_str)
            .collect::<Vec<_>>();
        parseCookieHeader(Some(&lines))
    })
}
pub fn getRequestCookies(req: &HttpRequest) -> &CookieRecord {
    req.cookies
        .as_ref()
        .unwrap_or_else(|| getParsedCookieHeader(req))
}
pub fn getRequestCookie<'a>(req: &'a HttpRequest, name: &str) -> Option<&'a str> {
    getRequestCookies(req).get(name).map(String::as_str)
}
pub fn getRequestSignedCookies(
    req: &HttpRequest,
    signer: Option<&CookieSigner>,
) -> Result<BTreeMap<String, HttpValue>, String> {
    if let Some(signer) = signer {
        let mut result = BTreeMap::new();
        for (name, value) in getParsedCookieHeader(req) {
            if let Some(value) = signer.unsign(value)? {
                result.insert(name.clone(), HttpValue::String(value));
            }
        }
        return Ok(result);
    }
    let cookies = req.signedCookies.as_ref().ok_or("Cannot read signed cookies: no cookie secret is configured. Pass \"cookies: { secret }\" to NestFactory.create().")?;
    Ok(cookies
        .iter()
        .filter(|(_, value)| **value != HttpValue::Bool(false))
        .map(|(name, value)| (name.clone(), value.clone()))
        .collect())
}
pub fn getRequestSignedCookie(
    req: &HttpRequest,
    name: &str,
    signer: Option<&CookieSigner>,
) -> Result<Option<HttpValue>, String> {
    if let Some(signer) = signer {
        return match getParsedCookieHeader(req).get(name) {
            Some(value) => Ok(signer.unsign(value)?.map(HttpValue::String)),
            None => Ok(None),
        };
    }
    Ok(getRequestSignedCookies(req, None)?.remove(name))
}
