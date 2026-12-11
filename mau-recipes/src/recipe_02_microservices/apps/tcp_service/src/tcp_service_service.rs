#[derive(Debug, Default, Clone, Copy)]
pub struct TcpServiceService;

impl TcpServiceService {
    pub fn get_hello(&self) -> &'static str {
        "Hello from \"TCP\" service!"
    }
}
