pub struct <%= classify(name) %>Pipe;

impl <%= classify(name) %>Pipe {
    pub fn transform<T>(&self, value: T) -> T {
        value
    }
}
