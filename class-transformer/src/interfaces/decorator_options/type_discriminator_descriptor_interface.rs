#[derive(Debug, Clone, PartialEq)]
pub struct DiscriminatorSubType {
    pub name: String,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DiscriminatorDescriptor {
    pub property: String,
    pub subTypes: Vec<DiscriminatorSubType>,
}
