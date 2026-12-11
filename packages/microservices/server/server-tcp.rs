use crate::{
    JsonSocketOptions, ReadPacket, RpcContext, Server, Transport, WritePacket,
    helpers::json_socket::{JsonSocketReader, writePacket},
    transformPatternToRoute,
};
use nest_core::{NativeTransport, NestApplicationContext, adapters::StreamFuture};
use std::{
    net::{Ipv4Addr, SocketAddr},
    sync::Arc,
    time::Duration,
};
use tokio::{
    net::{TcpListener, TcpStream},
    sync::{Mutex, mpsc, watch},
    task::{JoinHandle, JoinSet},
};

#[derive(Clone, Debug)]
pub struct TcpOptions {
    pub address: SocketAddr,
    pub maxConnections: usize,
    pub maxConcurrentRequestsPerConnection: usize,
    pub responseQueue: usize,
    pub shutdownTimeout: Duration,
    pub socket: JsonSocketOptions,
}
impl Default for TcpOptions {
    fn default() -> Self {
        Self {
            address: (Ipv4Addr::LOCALHOST, 3000).into(),
            maxConnections: 1024,
            maxConcurrentRequestsPerConnection: 32,
            responseQueue: 32,
            shutdownTimeout: Duration::from_secs(10),
            socket: JsonSocketOptions::default(),
        }
    }
}
struct Running {
    address: SocketAddr,
    shutdown: watch::Sender<bool>,
    task: JoinHandle<Result<(), String>>,
}
impl Drop for Running {
    fn drop(&mut self) {
        self.shutdown.send_replace(true);
        self.task.abort();
    }
}

#[derive(Clone)]
pub struct ServerTCP {
    handlers: Arc<Server>,
    options: TcpOptions,
    running: Arc<Mutex<Option<Running>>>,
}
impl ServerTCP {
    pub fn new(options: TcpOptions) -> Self {
        Self::withServer(options, Arc::new(Server::default()))
    }
    pub fn withServer(options: TcpOptions, handlers: Arc<Server>) -> Self {
        Self {
            options,
            handlers,
            running: Arc::new(Mutex::new(None)),
        }
    }
    pub fn server(&self) -> &Server {
        &self.handlers
    }

    pub async fn listen(&self) -> Result<SocketAddr, String> {
        let mut running = self.running.lock().await;
        if let Some(server) = running.as_ref().filter(|server| !server.task.is_finished()) {
            return Ok(server.address);
        }
        if self.options.maxConnections == 0
            || self.options.maxConcurrentRequestsPerConnection == 0
            || self.options.responseQueue == 0
            || self.options.socket.maxBufferSize == 0
        {
            return Err("TCP connection, request, queue and packet limits must be positive".into());
        }
        let listener = TcpListener::bind(self.options.address)
            .await
            .map_err(|error| error.to_string())?;
        let address = listener.local_addr().map_err(|error| error.to_string())?;
        let (shutdown, signal) = watch::channel(false);
        let handlers = self.handlers.clone();
        let options = self.options.clone();
        let task =
            tokio::spawn(
                async move { acceptConnections(listener, handlers, options, signal).await },
            );
        *running = Some(Running {
            address,
            shutdown,
            task,
        });
        Ok(address)
    }
    pub async fn getAddress(&self) -> Option<SocketAddr> {
        self.running
            .lock()
            .await
            .as_ref()
            .filter(|server| !server.task.is_finished())
            .map(|server| server.address)
    }
    pub async fn close(&self) -> Result<(), String> {
        let mut state = self.running.lock().await;
        let Some(mut running) = state.take() else {
            return Ok(());
        };
        running.shutdown.send_replace(true);
        match tokio::time::timeout(self.options.shutdownTimeout, &mut running.task).await {
            Ok(Ok(result)) => result,
            Ok(Err(error)) if error.is_cancelled() => Ok(()),
            Ok(Err(error)) => Err(error.to_string()),
            Err(_) => {
                running.task.abort();
                let _ = (&mut running.task).await;
                Ok(())
            }
        }
    }
}
impl NativeTransport for ServerTCP {
    fn start(&self, _: NestApplicationContext) -> StreamFuture {
        let server = self.clone();
        Box::pin(async move { server.listen().await.map(|_| ()) })
    }
    fn stop(&self) -> StreamFuture {
        let server = self.clone();
        Box::pin(async move { server.close().await })
    }
}

async fn acceptConnections(
    listener: TcpListener,
    server: Arc<Server>,
    options: TcpOptions,
    mut signal: watch::Receiver<bool>,
) -> Result<(), String> {
    let mut connections = JoinSet::new();
    while !*signal.borrow() {
        tokio::select! {
            biased;
            _ = signal.changed() => break,
            _ = connections.join_next(), if !connections.is_empty() => {},
            accepted = listener.accept(), if connections.len() < options.maxConnections => {
                let (stream, peer) = accepted.map_err(|error| error.to_string())?;
                let (server, options, signal) = (server.clone(), options.clone(), signal.clone());
                connections.spawn(async move { let _ = handleConnection(stream, peer, server, options, signal).await; });
            }
        }
    }
    drop(listener);
    while connections.join_next().await.is_some() {}
    Ok(())
}

async fn handleConnection(
    stream: TcpStream,
    peer: SocketAddr,
    server: Arc<Server>,
    options: TcpOptions,
    mut signal: watch::Receiver<bool>,
) -> std::io::Result<()> {
    let (reader, mut writer) = stream.into_split();
    let mut reader = JsonSocketReader::new(reader, options.socket.clone());
    let (responses, mut outbound) = mpsc::channel(options.responseQueue);
    let read = async move {
        let mut requests = JoinSet::new();
        loop {
            while requests.try_join_next().is_some() {}
            if requests.len() == options.maxConcurrentRequestsPerConnection {
                let _ = requests.join_next().await;
            }
            let Some(packet) = reader.readPacket::<ReadPacket>().await? else {
                break;
            };
            let (server, responses) = (server.clone(), responses.clone());
            requests.spawn(async move {
                dispatchPacket(server, peer, packet, responses).await;
            });
        }
        while requests.join_next().await.is_some() {}
        Ok(())
    };
    let write = async move {
        while let Some(response) = outbound.recv().await {
            writePacket(&mut writer, &response, &options.socket).await?;
        }
        Ok(())
    };
    if *signal.borrow() {
        return Ok(());
    }
    tokio::select! {
        biased;
        _ = signal.changed() => Ok(()),
        result = async { tokio::try_join!(read, write).map(|_| ()) } => result,
    }
}

async fn dispatchPacket(
    server: Arc<Server>,
    peer: SocketAddr,
    packet: ReadPacket,
    responses: mpsc::Sender<WritePacket>,
) {
    let context = RpcContext {
        transport: Transport::TCP,
        pattern: transformPatternToRoute(&packet.pattern),
        metadata: packet.metadata.clone(),
        peer: Some(peer),
    };
    server
        .dispatch(packet, context, |response| async {
            responses.send(response).await.is_ok()
        })
        .await;
}
