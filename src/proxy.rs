use std::collections::HashMap;
use tokio::sync::RwLock;
use plaza_foundation::core::{PlazaResult, PlazaError};
use serde::{Serialize, Deserialize};

/// Proxy protocol for forwarding connections.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ProxyProtocol {
    Tcp,
    Http,
    Socks5,
}

/// A proxy endpoint configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProxyEndpoint {
    pub id: String,
    pub protocol: ProxyProtocol,
    pub listen_addr: String,
    pub listen_port: u16,
    pub target_addr: String,
    pub target_port: u16,
    pub active: bool,
}

/// Guest-side proxy manager for forwarding host services into the VM.
pub struct ProxyManager {
    endpoints: RwLock<HashMap<String, ProxyEndpoint>>,
}

impl ProxyManager {
    pub fn new() -> Self {
        Self { endpoints: RwLock::new(HashMap::new()) }
    }

    pub async fn register_endpoint(&self, endpoint: ProxyEndpoint) -> PlazaResult<()> {
        let mut store = self.endpoints.write().await;
        if store.values().any(|e| e.listen_port == endpoint.listen_port && e.active) {
            return Err(PlazaError::Internal(format!("Port {} already in use", endpoint.listen_port)));
        }
        store.insert(endpoint.id.clone(), endpoint);
        Ok(())
    }

    pub async fn remove_endpoint(&self, id: &str) -> PlazaResult<()> {
        let mut store = self.endpoints.write().await;
        store.remove(id).ok_or_else(|| PlazaError::NotFound(format!("Proxy endpoint {}", id)))?;
        Ok(())
    }

    pub async fn list_endpoints(&self) -> Vec<ProxyEndpoint> {
        self.endpoints.read().await.values().cloned().collect()
    }

    pub async fn get_endpoint(&self, id: &str) -> PlazaResult<ProxyEndpoint> {
        self.endpoints.read().await.get(id).cloned()
            .ok_or_else(|| PlazaError::NotFound(format!("Proxy endpoint {}", id)))
    }

    pub async fn set_active(&self, id: &str, active: bool) -> PlazaResult<()> {
        let mut store = self.endpoints.write().await;
        let ep = store.get_mut(id).ok_or_else(|| PlazaError::NotFound(format!("Proxy endpoint {}", id)))?;
        ep.active = active;
        Ok(())
    }
}
