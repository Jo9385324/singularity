use std::sync::Arc;

use crate::event::event::Event;

/// Event Subscriber Trait
///
/// All event handlers must implement this trait.
/// Guarantees panic-safe execution contract.
pub trait EventSubscriber: Send + Sync {
    /// Handle event
    fn handle(&self, event: Arc<Event>);
}

/// Subscriber wrapper with priority
pub struct SubscriberEntry {
    pub priority: i32,
    pub handler: Arc<dyn EventSubscriber>,
}

impl SubscriberEntry {
    pub fn new(priority: i32, handler: Arc<dyn EventSubscriber>) -> Self {
        Self { priority, handler }
    }
}