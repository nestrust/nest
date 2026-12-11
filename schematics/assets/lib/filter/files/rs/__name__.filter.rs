pub struct <%= classify(name) %>Filter;

impl <%= classify(name) %>Filter {
    pub fn catch(&self, error: &str) -> String {
        error.to_string()
    }
}
