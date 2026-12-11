mod <%= snake(name) %>_controller;
mod <%= snake(name) %>_module;
mod <%= snake(name) %>_service;

fn main() {
    println!("{}", <%= snake(name) %>_controller::<%= classify(name) %>Controller::new().get_hello());
}
