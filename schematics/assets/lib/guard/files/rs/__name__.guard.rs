pub struct <%= classify(name) %>Guard;

impl <%= classify(name) %>Guard {
    pub fn can_activate(&self) -> bool {
        true
    }
}
