pub struct <%= classify(name) %>Gateway;

impl <%= classify(name) %>Gateway {
    pub fn namespace() -> &'static str {
        "<%= dasherize(name) %>"
    }
}
