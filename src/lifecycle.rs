use tokio::sync::watch;
use plaza_foundation::core::{PlazaResult, PlazaError};
use serde::{Serialize, Deserialize};

/// Guest agent lifecycle states.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AgentState {
    Starting,
    Ready,
    Busy,
    ShuttingDown,
    Stopped,
}

/// Manages the guest agent lifecycle with graceful shutdown support.
pub struct LifecycleManager {
    state_tx: watch::Sender<AgentState>,
    state_rx: watch::Receiver<AgentState>,
}

impl LifecycleManager {
    pub fn new() -> Self {
        let (tx, rx) = watch::channel(AgentState::Starting);
        Self { state_tx: tx, state_rx: rx }
    }

    pub fn current_state(&self) -> AgentState {
        self.state_rx.borrow().clone()
    }

    pub fn transition(&self, new_state: AgentState) -> PlazaResult<()> {
        let current = self.current_state();
        // Validate transition
        match (&current, &new_state) {
            (AgentState::Starting, AgentState::Ready) => {},
            (AgentState::Ready, AgentState::Busy) => {},
            (AgentState::Busy, AgentState::Ready) => {},
            (AgentState::Ready, AgentState::ShuttingDown) => {},
            (AgentState::Busy, AgentState::ShuttingDown) => {},
            (AgentState::ShuttingDown, AgentState::Stopped) => {},
            _ => return Err(PlazaError::Internal(
                format!("Invalid state transition: {:?} -> {:?}", current, new_state)
            )),
        }
        self.state_tx.send(new_state).map_err(|e| PlazaError::Internal(e.to_string()))
    }

    pub fn subscribe(&self) -> watch::Receiver<AgentState> {
        self.state_rx.clone()
    }

    pub async fn wait_for_ready(&self) {
        let mut rx = self.state_rx.clone();
        while *rx.borrow() != AgentState::Ready {
            if rx.changed().await.is_err() { break; }
        }
    }

    pub async fn wait_for_shutdown(&self) {
        let mut rx = self.state_rx.clone();
        while *rx.borrow() != AgentState::Stopped {
            if rx.changed().await.is_err() { break; }
        }
    }
}
