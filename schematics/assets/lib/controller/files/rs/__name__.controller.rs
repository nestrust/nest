pub struct <%= classify(name) %>Controller;

impl <%= classify(name) %>Controller {
    pub fn route() -> &'static str {
        "<%= dasherize(name) %>"
    }
}
