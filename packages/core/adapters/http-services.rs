use super::http_server::WireBody;
use hyper::{Request, Response, body::Incoming};
use std::{
    collections::BTreeMap,
    future::Future,
    pin::Pin,
    sync::{Arc, RwLock, Weak},
};

pub type HttpServiceFuture = Pin<Box<dyn Future<Output = Response<WireBody>> + Send>>;
pub type HttpService = Arc<dyn Fn(Request<Incoming>) -> HttpServiceFuture + Send + Sync>;
type Services = RwLock<BTreeMap<String, HttpService>>;

/// Registration follows the owning platform driver. Dropping it removes only its service.
pub struct HttpServiceMount {
    registry: Weak<Services>,
    path: String,
}
impl Drop for HttpServiceMount {
    fn drop(&mut self) {
        if let Some(registry) = self.registry.upgrade() {
            let removed = registry.write().unwrap().remove(&self.path);
            drop(removed);
        }
    }
}

#[derive(Default)]
pub(crate) struct HttpServices(Arc<Services>);
impl HttpServices {
    pub(crate) fn mount(
        &self,
        path: &str,
        service: HttpService,
    ) -> Result<HttpServiceMount, String> {
        let path = path.trim_end_matches('/');
        if !path.starts_with('/') || path.contains(['?', '#']) {
            return Err("HTTP service mount must be a non-root absolute path".into());
        }
        let mut services = self.0.write().unwrap();
        if services.contains_key(path) {
            return Err(format!("HTTP service is already mounted at {path}"));
        }
        services.insert(path.to_owned(), service);
        Ok(HttpServiceMount {
            registry: Arc::downgrade(&self.0),
            path: path.to_owned(),
        })
    }

    pub(crate) fn get(&self, path: &str) -> Option<HttpService> {
        self.0
            .read()
            .unwrap()
            .iter()
            .filter(|(prefix, _)| {
                path == prefix.as_str()
                    || path
                        .strip_prefix(prefix.as_str())
                        .is_some_and(|suffix| suffix.starts_with('/'))
            })
            .max_by_key(|(prefix, _)| prefix.len())
            .map(|(_, service)| service.clone())
    }
}
