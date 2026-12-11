#[derive(Debug, Default, Clone, Copy)]
pub struct ConsumerController;

impl ConsumerController {
    pub fn handle_ping(&self, payload: &str) -> String {
        payload.to_string()
    }
}
