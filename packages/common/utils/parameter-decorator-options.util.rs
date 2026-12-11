pub struct ParameterDecoratorOptions<T> {
    pub data: Option<T>,
    pub schema: Option<crate::Instance>,
}
pub fn isParameterDecoratorOptions(value: &crate::Instance) -> bool {
    value.is::<ParameterDecoratorOptions<String>>()
}
