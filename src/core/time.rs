use std::time::{SystemTime, UNIX_EPOCH};

/// Kernel Time Provider
pub struct KernelTime;

impl KernelTime {
    /// Return current kernel timestamp (nanoseconds)
    pub fn now_nanos() -> u128 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    }

    /// Return current kernel timestamp (milliseconds)
    pub fn now_millis() -> u128 {
        Self::now_nanos() / 1_000_000
    }
}