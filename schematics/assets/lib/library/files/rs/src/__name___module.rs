use crate::<%= snake(name) %>_service::<%= classify(name) %>Service;

pub struct <%= classify(name) %>Module {
    pub service: <%= classify(name) %>Service,
}
