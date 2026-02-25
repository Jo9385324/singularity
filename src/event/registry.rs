use std::collections::HashMap;
use std::sync::RwLock;

use crate::event::event::{
    EventType,
    EventPayload,
};

/// Runtime Event Registry
///
/// Responsible for:
/// - Event schema validation
/// - Payload domain mapping
/// - Runtime safety checks
pub struct EventRegistry {
    schemas: RwLock<HashMap<EventType, EventSchema>>,
}

#[derive(Clone)]
pub struct EventSchema {
    pub name: String,
    pub description: String,
    pub allowed_payloads: Vec<String>,
}

impl EventRegistry {
    pub fn new() -> Self {
        Self {
            schemas: RwLock::new(HashMap::new()),
        }
    }

    /// Register domain event schema
    pub fn register_schema(
        &self,
        event_type: EventType,
        schema: EventSchema,
    ) {
        let mut guard = self.schemas.write().unwrap();
        guard.insert(event_type, schema);
    }

    /// Validate event payload runtime schema
    pub fn validate_event(
        &self,
        event_type: &EventType,
        payload: &EventPayload,
    ) -> bool {
        let guard = self.schemas.read().unwrap();

        if let Some(schema) = guard.get(event_type) {
            let payload_type = format!("{:?}", payload);

            for allowed in &schema.allowed_payloads {
                if payload_type.contains(allowed) {
                    return true;
                }
            }

            return false;
        }

        true
    }
}