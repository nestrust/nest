pub struct <%= classify(name) %>Service;

impl <%= classify(name) %>Service {
    pub fn get_hello(&self) -> String {
        "Hello World!".to_string()
    }
}
