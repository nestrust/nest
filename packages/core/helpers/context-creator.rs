/// Explicit metadata replaces TS Reflect. Scope order is global, class, method.
pub trait ContextCreator<T: Clone> {
    fn createConcreteContext(&self, metadata: &[T]) -> Vec<T> {
        metadata.to_vec()
    }
    fn createContext(&self, global: &[T], class: &[T], method: &[T]) -> Vec<T> {
        let mut result = self.createConcreteContext(global);
        result.extend(self.createConcreteContext(class));
        result.extend(self.createConcreteContext(method));
        result
    }
}
