use crate::{
    adapters::{HttpRequest, HttpValue, ResponseRef},
    helpers::cookies::{
        cookie_signer::CookieSigner,
        request_cookies::{getRequestCookies, getRequestSignedCookie, getRequestSignedCookies},
    },
    injector::instance_wrapper::Instance,
    pipes::params_token_factory::RouteParamtypes,
};
use std::{collections::BTreeMap, sync::Arc};
pub type NextCallback = Arc<dyn Fn() + Send + Sync>;
/// Native error-aware route continuation. It is request-local, one-shot and
/// expires when the route execution ends. Legacy NextCallback delegates to it.
#[derive(Clone)]
pub struct NextControl(Arc<std::sync::Mutex<NextAction>>);
#[derive(Clone)]
pub(crate) enum NextAction {
    Active,
    Continue,
    Error(crate::exceptions::base_exception_filter::HttpError),
    Duplicate,
    Closed,
}
impl NextControl {
    pub(crate) fn new() -> Self {
        Self(Arc::new(std::sync::Mutex::new(NextAction::Active)))
    }
    fn request(&self, action: NextAction) -> Result<(), String> {
        let mut state = self.0.lock().unwrap();
        match &*state {
            NextAction::Active => {
                *state = action;
                Ok(())
            }
            NextAction::Closed => Err("route continuation expired".into()),
            _ => {
                *state = NextAction::Duplicate;
                Err("route continuation called twice".into())
            }
        }
    }
    pub fn next(&self) -> Result<(), String> {
        self.request(NextAction::Continue)
    }
    pub fn fail(
        &self,
        error: crate::exceptions::base_exception_filter::HttpError,
    ) -> Result<(), String> {
        self.request(NextAction::Error(error))
    }
    pub(crate) fn take(&self) -> NextAction {
        std::mem::replace(&mut *self.0.lock().unwrap(), NextAction::Closed)
    }
    pub(crate) fn callback(&self) -> NextCallback {
        let control = self.clone();
        Arc::new(move || {
            let _ = control.next();
        })
    }
}
pub struct RouteParamsFactory;
impl RouteParamsFactory {
    pub fn exchangeKeyForValue(
        &self,
        key: RouteParamtypes,
        data: Option<&str>,
        req: &Arc<HttpRequest>,
        res: &ResponseRef,
        next: &NextCallback,
    ) -> Result<Instance, String> {
        self.exchangeKeyForValueWithSigner(key, data, req, res, next, None)
    }
    pub fn exchangeKeyForValueWithSigner(
        &self,
        key: RouteParamtypes,
        data: Option<&str>,
        req: &Arc<HttpRequest>,
        res: &ResponseRef,
        next: &NextCallback,
        signer: Option<&CookieSigner>,
    ) -> Result<Instance, String> {
        use RouteParamtypes::*;
        let data = data.filter(|s| !s.is_empty());
        fn pick(map: &BTreeMap<String, HttpValue>, key: Option<&str>) -> HttpValue {
            key.map_or_else(
                || HttpValue::Object(map.clone()),
                |k| map.get(k).cloned().unwrap_or(HttpValue::Null),
            )
        }
        let value = match key {
            Request => return Ok(req.clone()),
            Response => return Ok(res.clone()),
            Next => return Ok(Arc::new(next.clone())),
            SseSignal => return Ok(Arc::new(req.cancellation())),
            Body => data.map_or_else(
                || req.body.clone(),
                |k| req.body.property(k).unwrap_or(HttpValue::Null),
            ),
            RawBody => HttpValue::Bytes(req.rawBody.clone()),
            Param => pick(&req.params, data),
            Query => pick(&req.query, data),
            Host => pick(&req.hosts, data),
            Headers => {
                let mut merged = BTreeMap::<String, Vec<String>>::new();
                for (name, values) in &req.headers {
                    merged
                        .entry(name.to_ascii_lowercase())
                        .or_default()
                        .extend(values.iter().cloned());
                }
                let m = merged
                    .into_iter()
                    .map(|(name, values)| {
                        let value = if values.len() == 1 {
                            HttpValue::String(values.into_iter().next().unwrap())
                        } else {
                            HttpValue::Array(values.into_iter().map(HttpValue::String).collect())
                        };
                        (name, value)
                    })
                    .collect();
                pick(&m, data.map(str::to_ascii_lowercase).as_deref())
            }
            Session => req.getSession().unwrap_or(HttpValue::Null),
            File | Files => {
                if let Some(name) = data {
                    // A named extraction selects upload metadata by field name.
                    let matches = match &req.files {
                        Some(HttpValue::Array(files)) => files
                            .iter()
                            .filter(|file| {
                                file.property("fieldname") == Some(HttpValue::String(name.into()))
                            })
                            .cloned()
                            .collect::<Vec<_>>(),
                        Some(HttpValue::Object(files)) => match files.get(name) {
                            Some(HttpValue::Array(files)) => files.clone(),
                            Some(file) => vec![file.clone()],
                            None => vec![],
                        },
                        _ => req
                            .file
                            .iter()
                            .filter(|file| {
                                file.property("fieldname") == Some(HttpValue::String(name.into()))
                            })
                            .cloned()
                            .collect(),
                    };
                    if key == File {
                        if matches.len() == 1 {
                            matches.into_iter().next().unwrap()
                        } else {
                            HttpValue::Null
                        }
                    } else {
                        HttpValue::Array(matches)
                    }
                } else if key == File {
                    req.file.clone().unwrap_or(HttpValue::Null)
                } else {
                    req.files.clone().unwrap_or(HttpValue::Null)
                }
            }
            Ip => req
                .ip
                .clone()
                .map(HttpValue::String)
                .unwrap_or(HttpValue::Null),
            Cookies => {
                let cookies = getRequestCookies(req)
                    .iter()
                    .map(|(k, v)| (k.clone(), HttpValue::String(v.clone())))
                    .collect();
                pick(&cookies, data)
            }
            SignedCookies => match data {
                Some(name) => getRequestSignedCookie(req, name, signer)?.unwrap_or(HttpValue::Null),
                None => HttpValue::Object(getRequestSignedCookies(req, signer)?),
            },
            Custom => {
                return Err("custom parameter requires a registered CustomParamFactory".into());
            }
        };
        Ok(Arc::new(value))
    }
}
