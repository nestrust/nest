#[derive(Debug, Default, Clone, Copy)]
pub struct AppService;

impl AppService {
    pub fn run(&self, date: impl Into<String>) -> String {
        serde_json::json!({
            "message": "My cron job just ran!",
            "date": date.into(),
        })
        .to_string()
    }
}
