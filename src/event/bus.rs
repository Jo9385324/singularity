use std::sync::Arc;

use crate::event::dispatcher::EventDispatcher;
use crate::event::event::Event;
use crate::event::subscriber::EventSubscriber;

/// Public Event Bus Gateway
pub struct EventBus {
    dispatcher: Arc<EventDispatcher>,
}

impl EventBus {
    /// Create new EventBus instance
    pub fn new(dispatcher: Arc<EventDispatcher>) -> Self {
        Self { dispatcher }
    }

    /// Subscribe event handler
    pub fn subscribe(&self, subscriber: Arc<dyn EventSubscriber>) {
        self.dispatcher.subscribe(subscriber);
    }

    /// Publish event into system
    pub fn publish(&self, event: Arc<Event>) {
        self.dispatcher.dispatch(event);
    }

    /// Start event processing runtime loop
    pub fn start(&self) {
        let dispatcher = self.dispatcher.clone();

        std::thread::spawn(move || {
            dispatcher.run();
        });
    }
}