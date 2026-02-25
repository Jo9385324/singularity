use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use crate::core::scheduler::Scheduler;
use crate::event::bus::EventBus;
use crate::event::event::{
    Event,
    EventPayload,
    EventPriority,
    EventType,
    ModuleId,
    SystemEvent,
};

/// Zone 0 Security Kernel Core
pub struct Kernel {
    running: Arc<AtomicBool>,
    scheduler: Arc<Scheduler>,
    event_bus: Arc<EventBus>,
}

impl Kernel {
    pub fn new(
        scheduler: Arc<Scheduler>,
        event_bus: Arc<EventBus>,
    ) -> Self {
        Self {
            running: Arc::new(AtomicBool::new(true)),
            scheduler,
            event_bus,
        }
    }

    /// Kernel boot sequence
    pub fn boot(&self) {
        let bus = self.event_bus.clone();

        bus.publish(Arc::new(Event::new(
            EventType::System,
            EventPriority::Critical,
            ModuleId::Kernel,
            EventPayload::System(SystemEvent::Boot),
            None,
        )));
    }

    /// Kernel shutdown sequence
    pub fn shutdown(&self) {
        self.running.store(false, Ordering::Relaxed);

        let bus = self.event_bus.clone();

        bus.publish(Arc::new(Event::new(
            EventType::System,
            EventPriority::Critical,
            ModuleId::Kernel,
            EventPayload::System(SystemEvent::Shutdown),
            None,
        )));
    }

    /// Kernel alive check
    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Relaxed)
    }
}