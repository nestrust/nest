/// Numeric indices follow NestJS RequestMethod enum, including WebDAV and QUERY.
pub const REQUEST_METHOD_MAP: [&str; 17] = [
    "get",
    "post",
    "put",
    "delete",
    "patch",
    "all",
    "options",
    "head",
    "search",
    "propfind",
    "proppatch",
    "mkcol",
    "copy",
    "move",
    "lock",
    "unlock",
    "query",
];
#[derive(Default)]
pub struct RouterMethodFactory;
impl RouterMethodFactory {
    pub fn get<T>(&self, target: impl Fn(&str) -> Option<T>, requestMethod: usize) -> Option<T> {
        REQUEST_METHOD_MAP
            .get(requestMethod)
            .and_then(|name| target(name))
            .or_else(|| target("use"))
    }
}
