mod app_controller;
mod app_module;
mod app_service;

fn main() {
    println!("{}", app_controller::AppController::new().get_hello());
}
