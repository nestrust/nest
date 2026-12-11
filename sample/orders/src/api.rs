use crate::{
    auth::AuthController,
    domain::{CreateOrder, InventoryReply, InventoryRequest, Problem, Reservation, Stock},
    transport::InventoryClient,
};
use nest_common::pipes::{ValidationPipe, ValidationPipeOptions};
use nest_core::{
    Controller, HttpError, Json,
    injector::instance_wrapper::InjectionToken,
    interfaces::module_definition_interface::{
        ModuleDefinition, ModuleMetadata, NativeInjectable, NativeProvider,
    },
    pipes::pipes_consumer::PipeTransform,
};
use nest_dto::with_class_validator;
use nest_websockets::{Gateway, GatewayClient, GatewayReply, WebSocketsController, WsException};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::{task::JoinSet, time::timeout};

#[derive(Default)]
pub struct OrderEvents {
    subscribers: Mutex<HashMap<String, (String, GatewayClient)>>,
}

impl OrderEvents {
    pub fn gateway(
        self: &Arc<Self>,
        inventory: InventoryClient,
    ) -> Result<Arc<WebSocketsController>, String> {
        let gateway = Gateway::new("/")
            .subscribeMessage("watch", {
                let events = self.clone();
                move |data, context| {
                    let inventory = inventory.clone();
                    let events = events.clone();
                    async move {
                        let sku = data
                            .as_str()
                            .ok_or_else(|| WsException::new("A SKU is required"))?;
                        let reply = inventory
                            .call(InventoryRequest::Stock(sku.into()))
                            .await
                            .map_err(|problem| WsException::new(problem.message()))?;
                        let InventoryReply::Stock(stock) = reply else {
                            return Err(WsException::new("Unexpected inventory response"));
                        };
                        events
                            .subscribers
                            .lock()
                            .unwrap()
                            .insert(context.client.id().into(), (sku.into(), context.client));
                        Ok(GatewayReply::Value(json!(stock)))
                    }
                }
            })
            .onDisconnect({
                let events = self.clone();
                move |client| {
                    let events = events.clone();
                    async move {
                        events.subscribers.lock().unwrap().remove(client.id());
                        Ok(())
                    }
                }
            });
        let controller = Arc::new(WebSocketsController::default());
        controller.registerGateway(gateway)?;
        Ok(controller)
    }

    async fn publish(&self, order: &Reservation) {
        let clients = self
            .subscribers
            .lock()
            .unwrap()
            .values()
            .filter(|(sku, _)| sku == &order.sku)
            .map(|(_, client)| client.clone())
            .collect::<Vec<_>>();
        let payload = json!(order);
        let mut sends = JoinSet::new();
        for client in clients {
            let payload = payload.clone();
            sends.spawn(async move {
                let _ = timeout(
                    Duration::from_millis(250),
                    client.emit("order.created", payload),
                )
                .await;
            });
        }
        while sends.join_next().await.is_some() {}
    }
}

struct OrdersController {
    inventory: Arc<InventoryClient>,
    events: Arc<OrderEvents>,
}

#[Controller("inventory")]
impl OrdersController {
    #[Inject]
    fn new(inventory: Arc<InventoryClient>, events: Arc<OrderEvents>) -> Self {
        Self { inventory, events }
    }

    #[Get("health")]
    fn health(&self) -> Json<Value> {
        Json(json!({"status": "ready"}))
    }

    #[Get("stock/:sku")]
    async fn stock(&self, #[Param("sku")] sku: String) -> Result<Json<Stock>, HttpError> {
        let reply = self
            .inventory
            .call(InventoryRequest::Stock(sku))
            .await
            .map_err(http_error)?;
        match reply {
            InventoryReply::Stock(stock) => Ok(Json(stock)),
            _ => Err(http_error(Problem::Unavailable)),
        }
    }

    #[Post("orders")]
    #[UsePipes(order_pipe())]
    async fn create_order(
        &self,
        #[Body(json)] order: CreateOrder,
    ) -> Result<Json<Reservation>, HttpError> {
        order.validate().map_err(http_error)?;
        let reply = self
            .inventory
            .call(InventoryRequest::Reserve(order))
            .await
            .map_err(http_error)?;
        let InventoryReply::Reserved(order) = reply else {
            return Err(http_error(Problem::Unavailable));
        };
        if order.created {
            self.events.publish(&order).await;
        }
        Ok(Json(order))
    }
}

fn order_pipe() -> PipeTransform {
    // Preserve the JSON input for Core's typed Body decoder after validation.
    with_class_validator::<CreateOrder>(ValidationPipe::new(ValidationPipeOptions::default()))
        .pipe()
}

fn http_error(problem: Problem) -> HttpError {
    let status = match problem {
        Problem::InvalidOrder => 400,
        Problem::UnknownProduct => 404,
        Problem::InsufficientStock | Problem::OrderConflict => 409,
        Problem::Unavailable => 503,
        Problem::Storage => 500,
    };
    HttpError::new(status, problem.message())
}

#[derive(Default)]
struct OrdersModule;

pub fn definition(
    inventory: InventoryClient,
    events: Option<Arc<OrderEvents>>,
) -> ModuleDefinition {
    ModuleDefinition::dynamic_module(metadata(inventory, events))
}

pub fn configured_definition(
    inventory: InventoryClient,
    events: Arc<OrderEvents>,
    config: ModuleDefinition,
    jwt: Option<nest_jwt::JwtModuleOptions>,
) -> ModuleDefinition {
    let mut module = metadata(inventory, Some(events));
    module.imports.push(config);
    if let Some(jwt) = jwt {
        module.imports.push(nest_jwt::JwtModule::register(jwt));
        module
            .imports
            .push(nest_passport::PassportModule::register(Arc::new(
                nest_passport::PassportRegistry::new(),
            )));
        module.controllers.push(AuthController::provider());
    }
    ModuleDefinition::dynamic_module(module)
}

fn metadata(inventory: InventoryClient, events: Option<Arc<OrderEvents>>) -> ModuleMetadata {
    let mut module = ModuleMetadata::new::<OrdersModule>("OrdersModule");
    module.controllers.push(OrdersController::provider());
    module.providers.push(NativeProvider::value(
        InjectionToken::of::<InventoryClient>(),
        "InventoryClient",
        Arc::new(inventory),
    ));
    if let Some(events) = events {
        module.providers.push(NativeProvider::value(
            InjectionToken::of::<OrderEvents>(),
            "OrderEvents",
            events,
        ));
    }
    module
}
