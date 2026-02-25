use std::panic::{self, AssertUnwindSafe};

/// Panic Guard Kernel
///
/// Provides runtime panic isolation.
pub struct PanicGuard;

impl PanicGuard {
    /// Execute closure safely with panic protection
    pub fn safe_execute<F, R>(f: F) -> Option<R>
    where
        F: FnOnce() -> R,
    {
        let result = panic::catch_unwind(AssertUnwindSafe(f));

        match result {
            Ok(value) => Some(value),
            Err(_) => {
                eprintln!("Kernel panic intercepted by PanicGuard");
                None
            }
        }
    }
}