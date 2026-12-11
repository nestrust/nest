use crate::contracts::parameter_metadata::ParamsMetadata;
pub trait ParamArgsMetadata {
    type Parameter;
    fn paramArgsMetadata(&self) -> &[Self::Parameter];
}
pub fn extendArrayMetadata<T>(previous: &mut Vec<T>, metadata: impl IntoIterator<Item = T>) {
    previous.extend(metadata);
}
pub fn getParamArgsMetadata<T: ParamArgsMetadata>(metadata: &T) -> &[T::Parameter] {
    metadata.paramArgsMetadata()
}
pub fn extendParamMetadata(metadata: &mut ParamsMetadata, extra: ParamsMetadata) {
    metadata.extend(extra);
}
