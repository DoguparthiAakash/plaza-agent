//! # plaza-agent
//!
//! Guest agent running inside PlazaVM instances.
//!
//! Provides:
//! - **IPC**: Typed host-guest communication channel
//! - **Telemetry**: Ring-buffer metrics collection with aggregation
//! - **Clipboard**: Bidirectional clipboard sync between host/guest
//! - **Lifecycle**: State machine for agent startup/shutdown
//! - **Proxy**: Port forwarding from host services into the VM

pub mod clipboard;
pub mod ipc;
pub mod lifecycle;
pub mod proxy;
pub mod telemetry;

pub use clipboard::{ClipboardBridge, ClipboardEntry, ClipboardFormat, ClipboardSource};
pub use ipc::{IpcChannel, IpcMessage, IpcMessageType};
pub use lifecycle::{LifecycleManager, AgentState};
pub use proxy::{ProxyManager, ProxyEndpoint, ProxyProtocol};
pub use telemetry::{TelemetryCollector, TelemetrySample};

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_ipc_send_command() {
        let ch = IpcChannel::new(16);
        ch.send_command("exec", serde_json::json!({"cmd": "ls"})).await.unwrap();
        ch.send_heartbeat().await.unwrap();
    }

    #[tokio::test]
    async fn test_telemetry_aggregation() {
        let tc = TelemetryCollector::new(100);
        for _ in 0..5 {
            tc.record(TelemetrySample::mock_sample()).await;
        }
        let avg = tc.average_cpu(5).await;
        assert!((avg - 12.5).abs() < 0.1);
        assert_eq!(tc.peak_memory_mb(5).await, 256);
    }

    #[tokio::test]
    async fn test_clipboard_sync() {
        let bridge = ClipboardBridge::new();
        bridge.set_host_clipboard(ClipboardEntry {
            format: ClipboardFormat::PlainText,
            data: b"Hello".to_vec(),
            text: Some("Hello".into()),
            timestamp: chrono::Utc::now().to_rfc3339(),
            source: ClipboardSource::Host,
        }).await;

        // Should auto-sync to guest
        let guest = bridge.get_guest_clipboard().await;
        assert!(guest.is_some());
        assert_eq!(guest.unwrap().text, Some("Hello".into()));
    }

    #[tokio::test]
    async fn test_lifecycle_transitions() {
        let lm = LifecycleManager::new();
        assert_eq!(lm.current_state(), AgentState::Starting);

        lm.transition(AgentState::Ready).unwrap();
        assert_eq!(lm.current_state(), AgentState::Ready);

        lm.transition(AgentState::ShuttingDown).unwrap();
        lm.transition(AgentState::Stopped).unwrap();
        assert_eq!(lm.current_state(), AgentState::Stopped);
    }

    #[tokio::test]
    async fn test_lifecycle_invalid_transition() {
        let lm = LifecycleManager::new();
        assert!(lm.transition(AgentState::Stopped).is_err()); // Can't go Starting->Stopped
    }
}
