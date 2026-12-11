pub struct <%= classify(name) %>Interceptor;

impl <%= classify(name) %>Interceptor {
    pub fn intercept<T>(&self, value: T) -> T {
        value
    }
}
