use std::fs;
use std::path::Path;
use std::sync::Arc;

use crate::event::bus::EventBus;
use crate::event::event::{
    Event,
    EventPayload,
    EventPriority,
    EventType,
    ModuleId,
    InstanceEvent,
};

/// Minecraft Installer Engine
pub struct MinecraftInstaller {
    event_bus: Arc<EventBus>,
}

impl MinecraftInstaller {
    pub fn new(event_bus: Arc<EventBus>) -> Self {
        Self { event_bus }
    }

    /// Install Minecraft runtime (simplified downloader logic placeholder)
    pub fn install_runtime(&self, version: &str, target_dir: &str) -> bool {
        let path = Path::new(target_dir);

        if !path.exists() {
            if fs::create_dir_all(path).is_err() {
                return false;
            }
        }

        // TODO Production version:
        // - Download manifest
        // - Resolve libraries
        // - Verify hashes
        // - Extract runtime assets

        self.send_install_event(version);

        true
    }

    /// Send installation event
    fn send_install_event(&self, version: &str) {
        let event = Event::new(
            EventType::Instance,
            EventPriority::High,
            ModuleId::InstanceManager,
            EventPayload::Instance(
                InstanceEvent::InstanceCreated {
                    instance_id: format!("mc-{}", version),
                },
            ),
            None,
        );

        self.event_bus.publish(Arc::new(event));
    }
}