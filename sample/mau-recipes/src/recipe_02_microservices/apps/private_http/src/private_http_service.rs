#[derive(Debug, Default, Clone, Copy)]
pub struct PrivateHttpService;

impl PrivateHttpService {
    pub fn get_hello(&self) -> &'static str {
        "Hello from \"private-http\" service!"
    }
}
