use std::collections::VecDeque;
use tokio::sync::RwLock;
use serde::{Serialize, Deserialize};

/// Telemetry sample from the guest agent.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetrySample {
    pub timestamp: String,
    pub cpu_percent: f64,
    pub memory_used_mb: u64,
    pub memory_total_mb: u64,
    pub disk_used_mb: u64,
    pub disk_total_mb: u64,
    pub network_rx_bytes: u64,
    pub network_tx_bytes: u64,
    pub load_avg_1m: f64,
    pub processes: u32,
}

/// Ring buffer telemetry collector with configurable retention.
pub struct TelemetryCollector {
    samples: RwLock<VecDeque<TelemetrySample>>,
    max_samples: usize,
}

impl TelemetryCollector {
    pub fn new(max_samples: usize) -> Self {
        Self {
            samples: RwLock::new(VecDeque::new()),
            max_samples,
        }
    }

    pub async fn record(&self, sample: TelemetrySample) {
        let mut buf = self.samples.write().await;
        buf.push_back(sample);
        while buf.len() > self.max_samples {
            buf.pop_front();
        }
    }

    pub async fn latest(&self) -> Option<TelemetrySample> {
        self.samples.read().await.back().cloned()
    }

    pub async fn history(&self, count: usize) -> Vec<TelemetrySample> {
        let buf = self.samples.read().await;
        buf.iter().rev().take(count).cloned().collect()
    }

    pub async fn average_cpu(&self, window: usize) -> f64 {
        let buf = self.samples.read().await;
        let recent: Vec<_> = buf.iter().rev().take(window).collect();
        if recent.is_empty() { return 0.0; }
        recent.iter().map(|s| s.cpu_percent).sum::<f64>() / recent.len() as f64
    }

    pub async fn peak_memory_mb(&self, window: usize) -> u64 {
        let buf = self.samples.read().await;
        buf.iter().rev().take(window).map(|s| s.memory_used_mb).max().unwrap_or(0)
    }

    /// Generate a mock sample (for testing).
    pub fn mock_sample() -> TelemetrySample {
        TelemetrySample {
            timestamp: chrono::Utc::now().to_rfc3339(),
            cpu_percent: 12.5,
            memory_used_mb: 256,
            memory_total_mb: 1024,
            disk_used_mb: 2048,
            disk_total_mb: 10240,
            network_rx_bytes: 1_048_576,
            network_tx_bytes: 524_288,
            load_avg_1m: 0.5,
            processes: 42,
        }
    }
}
