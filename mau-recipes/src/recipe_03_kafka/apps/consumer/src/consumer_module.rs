use super::consumer_controller::ConsumerController;

#[derive(Debug, Default, Clone, Copy)]
pub struct ConsumerModule {
    pub consumer_controller: ConsumerController,
}
