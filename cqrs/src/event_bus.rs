use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::sync::Arc;

use crate::AsyncContext;
use crate::command_bus::CommandBus;
use crate::exceptions::CqrsError;
use crate::interfaces::{
    Command, Event, EventHandler, FallibleEventHandler, IFallibleSaga, ISaga, Saga,
    UnhandledExceptionInfo,
};
use crate::unhandled_exception_bus::UnhandledExceptionBus;

type ErasedEventHandler =
    Arc<dyn Fn(&dyn Any, &mut EventBus) -> Result<(), CqrsError> + Send + Sync>;

pub type EventHandlerType<EventBase> = Box<dyn EventHandler<EventBase>>;
pub type EventOperator<EventBase> = Box<dyn Fn(EventBase) -> Option<EventBase> + Send + Sync>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnhandledEventCause {
    pub type_id: TypeId,
    pub type_name: &'static str,
}

pub struct EventBus {
    handlers: HashMap<TypeId, Vec<ErasedEventHandler>>,
    published: Vec<TypeId>,
    unhandled_exception_bus: UnhandledExceptionBus<UnhandledEventCause, CqrsError>,
    rethrow_unhandled: bool,
}

impl EventBus {
    pub fn new() -> Self {
        Self {
            handlers: HashMap::new(),
            published: Vec::new(),
            unhandled_exception_bus: UnhandledExceptionBus::new(),
            rethrow_unhandled: false,
        }
    }

    pub fn with_rethrow_unhandled(rethrow_unhandled: bool) -> Self {
        Self {
            rethrow_unhandled,
            ..Self::new()
        }
    }

    pub fn rethrow_unhandled(&self) -> bool {
        self.rethrow_unhandled
    }

    pub fn set_rethrow_unhandled(&mut self, rethrow_unhandled: bool) {
        self.rethrow_unhandled = rethrow_unhandled;
    }

    pub fn bind<E, H>(&mut self, handler: H)
    where
        E: Event,
        H: EventHandler<E> + 'static,
    {
        self.handlers
            .entry(TypeId::of::<E>())
            .or_default()
            .push(Arc::new(move |event, _event_bus| {
                let event = event
                    .downcast_ref::<E>()
                    .ok_or(CqrsError::InvalidEventsHandler)?;
                handler.handle(event);
                Ok(())
            }));
    }

    pub fn bind_fallible<E, H>(&mut self, handler: H)
    where
        E: Event,
        H: FallibleEventHandler<E> + 'static,
    {
        self.handlers
            .entry(TypeId::of::<E>())
            .or_default()
            .push(Arc::new(move |event, _event_bus| {
                let event = event
                    .downcast_ref::<E>()
                    .ok_or(CqrsError::InvalidEventsHandler)?;
                handler.handle(event)
            }));
    }

    pub fn bind_with_bus<E, F>(&mut self, handler: F)
    where
        E: Event,
        F: Fn(&E, &mut EventBus) -> Result<(), CqrsError> + Send + Sync + 'static,
    {
        self.handlers
            .entry(TypeId::of::<E>())
            .or_default()
            .push(Arc::new(move |event, event_bus| {
                let event = event
                    .downcast_ref::<E>()
                    .ok_or(CqrsError::InvalidEventsHandler)?;
                handler(event, event_bus)
            }));
    }

    pub fn publish<E>(&mut self, event: E) -> Result<(), CqrsError>
    where
        E: Event,
    {
        self.publish_ref(&event)
    }

    fn publish_ref<E>(&mut self, event: &E) -> Result<(), CqrsError>
    where
        E: Event,
    {
        let event_id = TypeId::of::<E>();
        self.published.push(event_id);

        if let Some(handlers) = self.handlers.get(&event_id).cloned() {
            let mut unhandled_errors = Vec::new();
            for handler in handlers {
                if let Err(error) = handler(event, self) {
                    if self.rethrow_unhandled {
                        return Err(error);
                    }
                    unhandled_errors.push(error);
                }
            }
            for error in unhandled_errors {
                self.unhandled_exception_bus
                    .publish(UnhandledExceptionInfo {
                        cause: UnhandledEventCause {
                            type_id: event_id,
                            type_name: std::any::type_name::<E>(),
                        },
                        exception: error,
                    });
            }
        }

        Ok(())
    }

    pub fn publish_with_context<E>(
        &mut self,
        event: E,
        async_context: &AsyncContext,
    ) -> Result<(), CqrsError>
    where
        E: Event,
    {
        async_context.attach_to(&event);
        self.publish_ref(&event)
    }

    pub fn publish_all<E>(&mut self, events: impl IntoIterator<Item = E>) -> Result<(), CqrsError>
    where
        E: Event,
    {
        for event in events {
            self.publish(event)?;
        }
        Ok(())
    }

    pub fn publish_all_with_context<E>(
        &mut self,
        events: impl IntoIterator<Item = E>,
        async_context: &AsyncContext,
    ) -> Result<(), CqrsError>
    where
        E: Event,
    {
        for event in events {
            self.publish_with_context(event, async_context)?;
        }
        Ok(())
    }

    pub fn published(&self) -> &[TypeId] {
        &self.published
    }

    pub fn unhandled_exceptions(
        &self,
    ) -> &[UnhandledExceptionInfo<UnhandledEventCause, CqrsError>] {
        self.unhandled_exception_bus.published()
    }

    pub fn unhandled_exception_bus(
        &self,
    ) -> &UnhandledExceptionBus<UnhandledEventCause, CqrsError> {
        &self.unhandled_exception_bus
    }
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new()
    }
}

type ErasedSaga = Box<
    dyn Fn(&dyn Any, &mut CommandBus) -> Result<Option<TypeId>, SagaExecutionError> + Send + Sync,
>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnhandledSagaCause {
    pub event_type_id: TypeId,
    pub event_type_name: &'static str,
    pub saga_name: &'static str,
    pub command_type_id: Option<TypeId>,
    pub command_type_name: Option<&'static str>,
}

struct SagaExecutionError {
    saga_name: &'static str,
    command_id: Option<TypeId>,
    command_name: Option<&'static str>,
    error: CqrsError,
}

pub struct SagaBus {
    sagas: HashMap<TypeId, Vec<ErasedSaga>>,
    unhandled_exception_bus: UnhandledExceptionBus<UnhandledSagaCause, CqrsError>,
    rethrow_unhandled: bool,
}

impl SagaBus {
    pub fn new() -> Self {
        Self {
            sagas: HashMap::new(),
            unhandled_exception_bus: UnhandledExceptionBus::new(),
            rethrow_unhandled: false,
        }
    }

    pub fn with_rethrow_unhandled(rethrow_unhandled: bool) -> Self {
        Self {
            rethrow_unhandled,
            ..Self::new()
        }
    }

    pub fn rethrow_unhandled(&self) -> bool {
        self.rethrow_unhandled
    }

    pub fn set_rethrow_unhandled(&mut self, rethrow_unhandled: bool) {
        self.rethrow_unhandled = rethrow_unhandled;
    }

    pub fn bind<E, C, S>(&mut self, saga: S)
    where
        E: Event,
        C: Command,
        S: ISaga<E, C> + 'static,
    {
        self.bind_named(std::any::type_name::<S>(), move |event: &E| {
            Ok(saga.handle(event))
        });
    }

    pub fn bind_fallible<E, C, S>(&mut self, saga: S)
    where
        E: Event,
        C: Command,
        S: IFallibleSaga<E, C> + 'static,
    {
        self.bind_named(std::any::type_name::<S>(), move |event: &E| {
            saga.handle(event)
        });
    }

    pub fn bind_named<E, C, F>(&mut self, saga_name: &'static str, saga: F)
    where
        E: Event,
        C: Command,
        F: Fn(&E) -> Result<Option<C>, CqrsError> + Send + Sync + 'static,
    {
        self.sagas
            .entry(TypeId::of::<E>())
            .or_default()
            .push(Box::new(move |event, command_bus| {
                let event = event
                    .downcast_ref::<E>()
                    .ok_or_else(|| SagaExecutionError {
                        saga_name,
                        command_id: None,
                        command_name: None,
                        error: CqrsError::InvalidSaga,
                    })?;
                if let Some(command) = saga(event).map_err(|error| SagaExecutionError {
                    saga_name,
                    command_id: None,
                    command_name: None,
                    error,
                })? {
                    if let Some(context) = AsyncContext::of(event) {
                        command_bus
                            .execute_with_context::<C, ()>(command, &context)
                            .map_err(|error| SagaExecutionError {
                                saga_name,
                                command_id: Some(TypeId::of::<C>()),
                                command_name: Some(std::any::type_name::<C>()),
                                error,
                            })?;
                    } else {
                        command_bus.execute::<C, ()>(command).map_err(|error| {
                            SagaExecutionError {
                                saga_name,
                                command_id: Some(TypeId::of::<C>()),
                                command_name: Some(std::any::type_name::<C>()),
                                error,
                            }
                        })?;
                    }
                    return Ok(Some(TypeId::of::<C>()));
                }
                Ok(None)
            }));
    }

    pub fn register<E, C>(&mut self, saga: Saga<E, C>) -> Result<(), CqrsError>
    where
        E: Event,
        C: Command,
    {
        self.register_optional(Some(saga))
    }

    pub fn register_optional<E, C>(&mut self, saga: Option<Saga<E, C>>) -> Result<(), CqrsError>
    where
        E: Event,
        C: Command,
    {
        let saga = saga.ok_or(CqrsError::InvalidSaga)?;
        self.bind::<E, C, _>(saga);
        Ok(())
    }

    pub fn execute<E>(
        &mut self,
        event: &E,
        command_bus: &mut CommandBus,
    ) -> Result<Vec<TypeId>, CqrsError>
    where
        E: Event,
    {
        let event_id = TypeId::of::<E>();
        let Some(sagas) = self.sagas.get(&event_id) else {
            return Ok(Vec::new());
        };

        let mut dispatched = Vec::new();
        let mut unhandled_errors = Vec::new();
        for saga in sagas {
            match saga(event, command_bus) {
                Ok(Some(command_id)) => dispatched.push(command_id),
                Ok(None) => {}
                Err(error) => {
                    if self.rethrow_unhandled {
                        return Err(error.error);
                    }
                    unhandled_errors.push(error);
                }
            }
        }
        for error in unhandled_errors {
            self.unhandled_exception_bus
                .publish(UnhandledExceptionInfo {
                    cause: UnhandledSagaCause {
                        event_type_id: event_id,
                        event_type_name: std::any::type_name::<E>(),
                        saga_name: error.saga_name,
                        command_type_id: error.command_id,
                        command_type_name: error.command_name,
                    },
                    exception: error.error,
                });
        }
        Ok(dispatched)
    }

    pub fn execute_all<E>(
        &mut self,
        events: impl IntoIterator<Item = E>,
        command_bus: &mut CommandBus,
    ) -> Result<Vec<TypeId>, CqrsError>
    where
        E: Event,
    {
        let mut dispatched = Vec::new();
        for event in events {
            dispatched.extend(self.execute(&event, command_bus)?);
        }
        Ok(dispatched)
    }

    pub fn saga_count_for<E>(&self) -> usize
    where
        E: Event,
    {
        self.sagas.get(&TypeId::of::<E>()).map_or(0, Vec::len)
    }

    pub fn unhandled_exceptions(&self) -> &[UnhandledExceptionInfo<UnhandledSagaCause, CqrsError>] {
        self.unhandled_exception_bus.published()
    }

    pub fn unhandled_exception_bus(&self) -> &UnhandledExceptionBus<UnhandledSagaCause, CqrsError> {
        &self.unhandled_exception_bus
    }
}

impl Default for SagaBus {
    fn default() -> Self {
        Self::new()
    }
}
