use crate::{NativeParamDecorator, contracts::parameter_decorator::ParameterTarget};
pub fn assignCustomParameterMetadata<M: ParameterTarget>(
    metadata: &mut M,
    index: usize,
    decorator: &NativeParamDecorator<M>,
) {
    decorator.apply(metadata, index);
}
