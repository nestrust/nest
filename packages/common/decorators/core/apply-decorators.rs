pub type Decorator<M> = Box<dyn Fn(&mut M) + Send + Sync>;
pub fn applyDecorators<M>(decorators: impl IntoIterator<Item = Decorator<M>>, target: &mut M) {
    for decorator in decorators {
        decorator(target);
    }
}
