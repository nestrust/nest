use crate::{NativeParamDecorator, contracts::parameter_decorator::ParameterTarget};
pub fn Bind<M: ParameterTarget>(metadata: &mut M, decorators: &[NativeParamDecorator<M>]) {
    for (index, decorator) in decorators.iter().enumerate() {
        decorator.apply(metadata, index);
    }
}
