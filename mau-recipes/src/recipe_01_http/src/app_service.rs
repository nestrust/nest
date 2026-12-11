#[derive(Debug, Default, Clone, Copy)]
pub struct AppService;

impl AppService {
    pub fn get_hello(&self) -> &'static str {
        "Hello World!"
    }
}
