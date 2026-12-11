use crate::<%= snake(name) %>_service::<%= classify(name) %>Service;

pub struct <%= classify(name) %>Controller {
    service: <%= classify(name) %>Service,
}

impl <%= classify(name) %>Controller {
    pub fn new(service: <%= classify(name) %>Service) -> Self {
        Self { service }
    }
}
