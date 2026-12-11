use std::any::{Any, TypeId};
use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_CONTEXT_ID: AtomicU64 = AtomicU64::new(1);

pub const ASYNC_CONTEXT_ATTRIBUTE: &str = "ASYNC_CONTEXT_ATTRIBUTE";

#[derive(Debug, Clone, Copy, Eq)]
struct AttachmentKey {
    type_id: TypeId,
    address: usize,
}

impl AttachmentKey {
    fn for_target<T: Any + Send + Sync>(target: &T) -> Self {
        Self {
            type_id: TypeId::of::<T>(),
            address: std::ptr::from_ref(target).cast::<()>() as usize,
        }
    }
}

impl PartialEq for AttachmentKey {
    fn eq(&self, other: &Self) -> bool {
        self.type_id == other.type_id && self.address == other.address
    }
}

impl Hash for AttachmentKey {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.type_id.hash(state);
        self.address.hash(state);
    }
}

thread_local! {
    static ATTACHMENTS: RefCell<HashMap<AttachmentKey, AsyncContext>> = RefCell::new(HashMap::new());
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AsyncContext {
    id: u64,
}

impl AsyncContext {
    pub fn new() -> Self {
        Self {
            id: NEXT_CONTEXT_ID.fetch_add(1, Ordering::Relaxed),
        }
    }

    pub fn id(&self) -> u64 {
        self.id
    }

    pub fn attach_to<T: Any + Send + Sync>(&self, message: &T) {
        ATTACHMENTS.with(|attachments| {
            attachments
                .borrow_mut()
                .insert(AttachmentKey::for_target(message), *self);
        });
    }

    pub fn of<T: Any + Send + Sync>(message: &T) -> Option<Self> {
        ATTACHMENTS.with(|attachments| {
            attachments
                .borrow()
                .get(&AttachmentKey::for_target(message))
                .copied()
        })
    }

    pub fn is_attached<T: Any + Send + Sync>(message: &T) -> bool {
        Self::of(message).is_some()
    }

    pub fn merge<F, T>(from: &F, to: &T)
    where
        F: Any + Send + Sync,
        T: Any + Send + Sync,
    {
        if let Some(context) = Self::of(from) {
            context.attach_to(to);
        }
    }

    pub fn detach_from<T: Any + Send + Sync>(message: &T) -> Option<Self> {
        ATTACHMENTS.with(|attachments| {
            attachments
                .borrow_mut()
                .remove(&AttachmentKey::for_target(message))
        })
    }

    pub fn detach_all() {
        ATTACHMENTS.with(|attachments| attachments.borrow_mut().clear());
    }
}

impl Default for AsyncContext {
    fn default() -> Self {
        Self::new()
    }
}
