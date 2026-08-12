use std::collections::HashMap;
use tokio::sync::{mpsc, RwLock};
use serde::{Serialize, Deserialize};
use plaza_foundation::core::{PlazaResult, PlazaError};

/// IPC message exchanged between the host and the guest agent.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IpcMessage {
    pub id: String,
    pub msg_type: IpcMessageType,
    pub payload: serde_json::Value,
    pub timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum IpcMessageType {
    Heartbeat,
    Command,
    Response,
    Event,
    Error,
}

/// IPC channel for host-guest communication via virtio-serial or TCP.
pub struct IpcChannel {
    outbound_tx: mpsc::Sender<IpcMessage>,
    outbound_rx: RwLock<Option<mpsc::Receiver<IpcMessage>>>,
    inbound_tx: mpsc::Sender<IpcMessage>,
    inbound_rx: RwLock<Option<mpsc::Receiver<IpcMessage>>>,
    handlers: RwLock<HashMap<String, Box<dyn Fn(IpcMessage) -> IpcMessage + Send + Sync>>>,
}

impl IpcChannel {
    pub fn new(buffer_size: usize) -> Self {
        let (out_tx, out_rx) = mpsc::channel(buffer_size);
        let (in_tx, in_rx) = mpsc::channel(buffer_size);
        Self {
            outbound_tx: out_tx,
            outbound_rx: RwLock::new(Some(out_rx)),
            inbound_tx: in_tx,
            inbound_rx: RwLock::new(Some(in_rx)),
            handlers: RwLock::new(HashMap::new()),
        }
    }

    pub async fn send(&self, msg: IpcMessage) -> PlazaResult<()> {
        self.outbound_tx.send(msg).await
            .map_err(|e| PlazaError::Internal(format!("IPC send failed: {}", e)))
    }

    pub async fn send_command(&self, command: &str, payload: serde_json::Value) -> PlazaResult<()> {
        self.send(IpcMessage {
            id: uuid::Uuid::new_v4().to_string(),
            msg_type: IpcMessageType::Command,
            payload: serde_json::json!({ "command": command, "args": payload }),
            timestamp: chrono::Utc::now().to_rfc3339(),
        }).await
    }

    pub async fn send_heartbeat(&self) -> PlazaResult<()> {
        self.send(IpcMessage {
            id: uuid::Uuid::new_v4().to_string(),
            msg_type: IpcMessageType::Heartbeat,
            payload: serde_json::json!({ "status": "alive" }),
            timestamp: chrono::Utc::now().to_rfc3339(),
        }).await
    }

    /// Take the inbound receiver for processing (can only be called once).
    pub async fn take_inbound_receiver(&self) -> Option<mpsc::Receiver<IpcMessage>> {
        self.inbound_rx.write().await.take()
    }

    /// Get the inbound sender for posting messages from the host side.
    pub fn inbound_sender(&self) -> mpsc::Sender<IpcMessage> {
        self.inbound_tx.clone()
    }
}
