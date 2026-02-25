use std::sync::Arc;

use crate::core::kernel::Kernel;
use crate::core::scheduler::Scheduler;
use crate::event::bus::EventBus;

/// Platform Runtime Engine
pub struct CoreEngine {
    kernel: Arc<Kernel>,
    scheduler: Arc<Scheduler>,
    event_bus: Arc<EventBus>,
}

impl CoreEngine {
    pub fn new(
        kernel: Arc<Kernel>,
        scheduler: Arc<Scheduler>,
        event_bus: Arc<EventBus>,
    ) -> Self {
        Self {
            kernel,
            scheduler,
            event_bus,
        }
    }

    /// Boot platform runtime
    pub fn boot(&self) {
        self.kernel.boot();
    }

    /// Shutdown platform runtime safely
    pub fn shutdown(&self) {
        self.kernel.shutdown();
        self.scheduler.shutdown();
    }
}