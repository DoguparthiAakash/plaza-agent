use tokio::sync::RwLock;
use serde::{Serialize, Deserialize};

/// Clipboard content type.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ClipboardFormat {
    PlainText,
    RichText,
    Html,
    Image,
    FilePaths,
}

/// A clipboard entry shared between host and guest.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClipboardEntry {
    pub format: ClipboardFormat,
    pub data: Vec<u8>,
    pub text: Option<String>,
    pub timestamp: String,
    pub source: ClipboardSource,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ClipboardSource {
    Host,
    Guest,
}

/// Bidirectional clipboard bridge between host and guest.
pub struct ClipboardBridge {
    host_clipboard: RwLock<Option<ClipboardEntry>>,
    guest_clipboard: RwLock<Option<ClipboardEntry>>,
    sync_enabled: RwLock<bool>,
}

impl ClipboardBridge {
    pub fn new() -> Self {
        Self {
            host_clipboard: RwLock::new(None),
            guest_clipboard: RwLock::new(None),
            sync_enabled: RwLock::new(true),
        }
    }

    pub async fn set_host_clipboard(&self, entry: ClipboardEntry) {
        let mut clip = self.host_clipboard.write().await;
        *clip = Some(entry.clone());
        // Auto-sync to guest if enabled
        if *self.sync_enabled.read().await {
            let mut guest = self.guest_clipboard.write().await;
            *guest = Some(entry);
        }
    }

    pub async fn set_guest_clipboard(&self, entry: ClipboardEntry) {
        let mut clip = self.guest_clipboard.write().await;
        *clip = Some(entry.clone());
        if *self.sync_enabled.read().await {
            let mut host = self.host_clipboard.write().await;
            *host = Some(entry);
        }
    }

    pub async fn get_host_clipboard(&self) -> Option<ClipboardEntry> {
        self.host_clipboard.read().await.clone()
    }

    pub async fn get_guest_clipboard(&self) -> Option<ClipboardEntry> {
        self.guest_clipboard.read().await.clone()
    }

    pub async fn set_sync_enabled(&self, enabled: bool) {
        *self.sync_enabled.write().await = enabled;
    }

    pub async fn clear(&self) {
        *self.host_clipboard.write().await = None;
        *self.guest_clipboard.write().await = None;
    }
}
