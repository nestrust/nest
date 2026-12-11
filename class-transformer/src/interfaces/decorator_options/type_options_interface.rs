use crate::interfaces::DiscriminatorDescriptor;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct TypeOptions {
    pub discriminator: Option<DiscriminatorDescriptor>,
    pub keepDiscriminatorProperty: bool,
}
