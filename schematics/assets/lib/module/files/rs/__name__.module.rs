pub struct <%= classify(name) %>Module;

impl <%= classify(name) %>Module {
    pub fn name() -> &'static str {
        "<%= dasherize(name) %>"
    }
}
