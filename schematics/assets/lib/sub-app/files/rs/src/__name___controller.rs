use crate::<%= snake(name) %>_service::<%= classify(name) %>Service;

pub struct <%= classify(name) %>Controller {
    service: <%= classify(name) %>Service,
}

impl <%= classify(name) %>Controller {
    pub fn new() -> Self {
        Self { service: <%= classify(name) %>Service }
    }

    pub fn get_hello(&self) -> String {
        self.service.get_hello()
    }
}
