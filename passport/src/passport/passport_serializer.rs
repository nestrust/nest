use serde_json::Value;
use std::sync::{Arc, Mutex, OnceLock};

pub type SerializerCallback = Box<dyn FnOnce(Result<Value, String>) + Send>;

pub trait PassportSerializer: Send + Sync + 'static {
    fn serializeUser(&self, user: Value, done: SerializerCallback);
    fn deserializeUser(&self, payload: Value, done: SerializerCallback);

    fn getPassportInstance(&self) -> &'static SerializerRegistry {
        globalSerializerRegistry()
    }

    fn register(self: Arc<Self>)
    where
        Self: Sized,
    {
        self.getPassportInstance().set(self);
    }
}

pub struct SerializerRegistry {
    serializer: Mutex<Option<Arc<dyn PassportSerializer>>>,
}

impl SerializerRegistry {
    pub fn new() -> Self {
        Self {
            serializer: Mutex::new(None),
        }
    }

    pub fn set(&self, serializer: Arc<dyn PassportSerializer>) {
        *self
            .serializer
            .lock()
            .expect("passport serializer lock poisoned") = Some(serializer);
    }

    pub fn serializeUser(&self, user: Value) -> Result<Value, String> {
        let serializer = self
            .serializer
            .lock()
            .expect("passport serializer lock poisoned")
            .clone()
            .ok_or_else(|| "passport serializer is not registered".to_string())?;
        let result = Arc::new(Mutex::new(None));
        let result_for_callback = Arc::clone(&result);
        serializer.serializeUser(
            user,
            Box::new(move |value| {
                *result_for_callback
                    .lock()
                    .expect("passport serializer callback lock poisoned") = Some(value);
            }),
        );
        result
            .lock()
            .expect("passport serializer result lock poisoned")
            .clone()
            .unwrap_or_else(|| Err("passport serializer did not call done".to_string()))
    }

    pub fn deserializeUser(&self, payload: Value) -> Result<Value, String> {
        let serializer = self
            .serializer
            .lock()
            .expect("passport serializer lock poisoned")
            .clone()
            .ok_or_else(|| "passport serializer is not registered".to_string())?;
        let result = Arc::new(Mutex::new(None));
        let result_for_callback = Arc::clone(&result);
        serializer.deserializeUser(
            payload,
            Box::new(move |value| {
                *result_for_callback
                    .lock()
                    .expect("passport serializer callback lock poisoned") = Some(value);
            }),
        );
        result
            .lock()
            .expect("passport serializer result lock poisoned")
            .clone()
            .unwrap_or_else(|| Err("passport serializer did not call done".to_string()))
    }
}

impl Default for SerializerRegistry {
    fn default() -> Self {
        Self::new()
    }
}

pub fn globalSerializerRegistry() -> &'static SerializerRegistry {
    static SERIALIZERS: OnceLock<SerializerRegistry> = OnceLock::new();
    SERIALIZERS.get_or_init(SerializerRegistry::new)
}
