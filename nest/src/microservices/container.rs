//! Client container port for upstream `container.ts`.

use crate::microservices::client::ClientProxyInstance;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ClientsContainer {
    clients: Vec<ClientProxyInstance>,
}

impl ClientsContainer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get_all_clients(&self) -> &[ClientProxyInstance] {
        &self.clients
    }

    pub fn add_client(&mut self, client: ClientProxyInstance) {
        self.clients.push(client);
    }

    pub fn clear(&mut self) {
        self.clients.clear();
    }
}
