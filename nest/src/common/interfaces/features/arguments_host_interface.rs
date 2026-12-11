//! Port path for upstream `packages/common/interfaces/features/arguments-host.interface`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContextType {
    Http,
    Rpc,
    Ws,
}

pub trait ArgumentsHost {
    fn get_type(&self) -> ContextType {
        ContextType::Http
    }

    fn len(&self) -> usize {
        0
    }

    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
