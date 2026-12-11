use bytes::Bytes;
use futures_util::{SinkExt, StreamExt};
use http_body_util::{BodyExt, Full};
use hyper::{Request, Response, StatusCode, body::Incoming, header::ORIGIN};
use hyper_util::rt::TokioIo;
use nest_core::{
    AbstractHttpAdapter, ApplicationConfig, NativeWebSocketAdapter, NestApplicationContext,
    adapters::{
        StreamFuture,
        http_server::WireBody,
        http_services::{HttpService, HttpServiceMount},
    },
};
use nest_websockets::{
    BaseWsExceptionFilter, GatewayClient, GatewayReply, WebSocketsController, WsException,
    WsResponse,
};
use serde_json::Value;
use std::{
    sync::{
        Arc, Mutex, Weak,
        atomic::{AtomicU64, Ordering},
    },
    time::Duration,
};
use tokio::{
    sync::{mpsc, watch},
    task::JoinSet,
};
use tokio_tungstenite::{
    WebSocketStream,
    tungstenite::{
        Message,
        handshake::server::create_response,
        protocol::{Role, WebSocketConfig},
    },
};

#[derive(Clone, Debug)]
pub struct WsAdapterOptions {
    pub path: String,
    pub allowedOrigins: Option<Vec<String>>,
    pub maxConnections: usize,
    pub maxMessageBytes: usize,
    pub outboundQueue: usize,
    pub shutdownTimeout: Duration,
}
impl Default for WsAdapterOptions {
    fn default() -> Self {
        Self {
            path: "/ws".into(),
            allowedOrigins: None,
            maxConnections: 1024,
            maxMessageBytes: 1024 * 1024,
            outboundQueue: 32,
            shutdownTimeout: Duration::from_secs(5),
        }
    }
}

struct State {
    accepting: bool,
    config: Weak<ApplicationConfig>,
    mount: Option<HttpServiceMount>,
    shutdown: watch::Sender<bool>,
    connections: JoinSet<()>,
}
impl Default for State {
    fn default() -> Self {
        Self {
            accepting: false,
            config: Weak::new(),
            mount: None,
            shutdown: watch::channel(false).0,
            connections: JoinSet::new(),
        }
    }
}
#[derive(Clone)]
pub struct WsAdapter {
    gateway: Arc<WebSocketsController>,
    options: WsAdapterOptions,
    state: Arc<Mutex<State>>,
    ids: Arc<AtomicU64>,
}
impl WsAdapter {
    pub fn new(gateway: Arc<WebSocketsController>, options: WsAdapterOptions) -> Self {
        Self {
            gateway,
            options,
            state: Arc::new(Mutex::new(State::default())),
            ids: Arc::new(AtomicU64::new(1)),
        }
    }
}
impl NativeWebSocketAdapter for WsAdapter {
    fn rejectClients(&self) -> Result<(), String> {
        self.state.lock().unwrap().accepting = false;
        Ok(())
    }
    fn register(
        &self,
        _: NestApplicationContext,
        config: Arc<ApplicationConfig>,
        _: Arc<dyn AbstractHttpAdapter>,
    ) -> StreamFuture {
        let mut state = self.state.lock().unwrap();
        let result = if self.options.maxConnections == 0
            || self.options.maxMessageBytes == 0
            || self.options.outboundQueue == 0
        {
            Err("WebSocket connection, message and queue limits must be positive".into())
        } else if state.mount.is_some() {
            if state.config.ptr_eq(&Arc::downgrade(&config)) {
                Ok(())
            } else {
                Err("WebSocket adapter is attached to another application".into())
            }
        } else {
            let runtime = Arc::downgrade(&self.state);
            let (gateway, options, ids) =
                (self.gateway.clone(), self.options.clone(), self.ids.clone());
            let service: HttpService = Arc::new(move |request| {
                let (runtime, gateway, options, ids) = (
                    runtime.clone(),
                    gateway.clone(),
                    options.clone(),
                    ids.clone(),
                );
                Box::pin(async move { upgrade(request, runtime, gateway, options, ids) })
            });
            config
                .mountHttpService(&self.options.path, service)
                .map(|mount| {
                    state.shutdown = watch::channel(false).0;
                    state.config = Arc::downgrade(&config);
                    state.mount = Some(mount);
                })
        };
        Box::pin(async move { result })
    }
    fn acceptClients(&self) -> Result<(), String> {
        self.state.lock().unwrap().accepting = true;
        Ok(())
    }
    fn close(&self) -> StreamFuture {
        let adapter = self.clone();
        Box::pin(async move {
            let (mount, mut connections) = {
                let mut state = adapter.state.lock().unwrap();
                state.accepting = false;
                state.shutdown.send_replace(true);
                (state.mount.take(), std::mem::take(&mut state.connections))
            };
            drop(mount);
            if tokio::time::timeout(adapter.options.shutdownTimeout, async {
                while connections.join_next().await.is_some() {}
            })
            .await
            .is_err()
            {
                connections.shutdown().await;
            }
            Ok(())
        })
    }
}

fn upgrade(
    mut request: Request<Incoming>,
    runtime: Weak<Mutex<State>>,
    gateway: Arc<WebSocketsController>,
    options: WsAdapterOptions,
    ids: Arc<AtomicU64>,
) -> Response<WireBody> {
    if let Some(allowed) = &options.allowedOrigins {
        let originHeaders = request.headers().get_all(ORIGIN);
        let mut origins = originHeaders.iter();
        let origin = origins.next().and_then(|origin| origin.to_str().ok());
        if origins.next().is_some()
            || !origin.is_some_and(|origin| allowed.iter().any(|allowed| allowed == origin))
        {
            return emptyResponse(StatusCode::FORBIDDEN);
        }
    }
    let mut handshake = Request::new(());
    *handshake.method_mut() = request.method().clone();
    *handshake.headers_mut() = request.headers().clone();
    *handshake.version_mut() = request.version();
    *handshake.uri_mut() = request.uri().clone();
    let Ok(response) = create_response(&handshake) else {
        return emptyResponse(StatusCode::BAD_REQUEST);
    };
    let Some(runtime) = runtime.upgrade() else {
        return emptyResponse(StatusCode::SERVICE_UNAVAILABLE);
    };
    let mut state = runtime.lock().unwrap();
    while state.connections.try_join_next().is_some() {}
    if !state.accepting || state.connections.len() >= options.maxConnections {
        return emptyResponse(StatusCode::SERVICE_UNAVAILABLE);
    }
    let upgraded = hyper::upgrade::on(&mut request);
    let mut shutdown = state.shutdown.subscribe();
    state.connections.spawn(async move {
        if *shutdown.borrow() {
            return;
        }
        let socket = tokio::select! {
            biased;
            _ = shutdown.changed() => return,
            result = upgraded => match result { Ok(socket) => socket, Err(_) => return },
        };
        let config = WebSocketConfig::default()
            .max_message_size(Some(options.maxMessageBytes))
            .max_frame_size(Some(options.maxMessageBytes));
        let websocket =
            WebSocketStream::from_raw_socket(TokioIo::new(socket), Role::Server, Some(config))
                .await;
        let id = ids.fetch_add(1, Ordering::Relaxed).to_string();
        serveSocket(websocket, gateway, id, options.outboundQueue, shutdown).await;
    });
    drop(state);
    response.map(|()| emptyBody())
}

async fn serveSocket(
    websocket: WebSocketStream<TokioIo<hyper::upgrade::Upgraded>>,
    gateway: Arc<WebSocketsController>,
    id: String,
    capacity: usize,
    mut shutdown: watch::Receiver<bool>,
) {
    let (sender, mut receiver) = mpsc::channel::<Value>(capacity);
    let client = GatewayClient::new(id, "/".into(), {
        let sender = sender.clone();
        move |event| {
            let sender = sender.clone();
            async move {
                sender
                    .send(serde_json::to_value(event).map_err(|_| WsException::internal())?)
                    .await
                    .map_err(|_| WsException::new("WebSocket connection is closed"))
            }
        }
    });
    let (mut sink, mut source) = websocket.split();
    if !*shutdown.borrow() {
        let read = async {
            let exceptions = BaseWsExceptionFilter::default();
            if gateway.handleConnection(client.clone()).await.is_err() {
                return;
            }
            while let Some(Ok(message)) = source.next().await {
                let event = match message {
                    Message::Text(text) => serde_json::from_str::<WsResponse>(&text),
                    Message::Binary(bytes) => serde_json::from_slice::<WsResponse>(&bytes),
                    Message::Close(_) => break,
                    _ => continue,
                };
                let Ok(event) = event else {
                    continue;
                };
                let response = gateway
                    .handleMessage(&event.event, event.data.clone(), client.clone())
                    .await;
                let value = match response {
                    Ok(GatewayReply::None | GatewayReply::Value(Value::Null)) => continue,
                    Ok(GatewayReply::Value(value)) => value,
                    Ok(GatewayReply::Event(event)) => {
                        serde_json::to_value(event).unwrap_or(Value::Null)
                    }
                    Err(error) => serde_json::to_value(
                        exceptions.handleError(&error, Some((&event.event, &event.data))),
                    )
                    .unwrap_or(Value::Null),
                };
                if sender.send(value).await.is_err() {
                    break;
                }
            }
        };
        let write = async {
            while let Some(value) = receiver.recv().await {
                if sink
                    .send(Message::Text(value.to_string().into()))
                    .await
                    .is_err()
                {
                    break;
                }
            }
        };
        tokio::select! {
            biased;
            _ = shutdown.changed() => {},
            _ = read => {},
            _ = write => {},
        }
    }
    // A disconnect hook can emit to another client, but cannot enqueue to its own closed socket.
    receiver.close();
    drop(receiver);
    let _ = tokio::time::timeout(Duration::from_secs(1), sink.close()).await;
    gateway.handleDisconnect(client).await;
}

fn emptyBody() -> WireBody {
    Full::new(Bytes::new())
        .map_err(|never| match never {})
        .boxed_unsync()
}
fn emptyResponse(status: StatusCode) -> Response<WireBody> {
    let mut response = Response::new(emptyBody());
    *response.status_mut() = status;
    response
}
