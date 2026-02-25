use std::collections::BinaryHeap;
use std::sync::{Arc, Mutex};

use crate::event::event::{
    Event,
    EventPriority,
};
use crate::event::subscriber::EventSubscriber;

/// Priority wrapper for heap ordering
#[derive(Clone)]
struct QueuedEvent {
    priority: EventPriority,
    event: Arc<Event>,
}

impl PartialEq for QueuedEvent {
    fn eq(&self, other: &Self) -> bool {
        self.priority == other.priority
    }
}

impl Eq for QueuedEvent {}

impl PartialOrd for QueuedEvent {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for QueuedEvent {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.priority.cmp(&other.priority)
    }
}

/// Event Dispatcher Kernel
pub struct EventDispatcher {
    queue: Arc<Mutex<BinaryHeap<QueuedEvent>>>,
    subscribers: Arc<Mutex<Vec<Arc<dyn EventSubscriber>>>>,
}

impl EventDispatcher {
    pub fn new() -> Self {
        Self {
            queue: Arc::new(Mutex::new(BinaryHeap::new())),
            subscribers: Arc::new(Mutex::new(Vec::new())),
        }
    }

    /// Register subscriber
    pub fn subscribe(&self, subscriber: Arc<dyn EventSubscriber>) {
        let mut subs = self.subscribers.lock().unwrap();
        subs.push(subscriber);
    }

    /// Push event into dispatcher queue
    pub fn dispatch(&self, event: Arc<Event>) {
        let mut queue = self.queue.lock().unwrap();

        queue.push(QueuedEvent {
            priority: event.priority,
            event,
        });
    }

    /// Start dispatcher processing loop
    pub fn run(&self) {
        loop {
            let event_opt = {
                let mut queue = self.queue.lock().unwrap();
                queue.pop()
            };

            if let Some(queued) = event_opt {
                self.process_event(queued.event);
            } else {
                std::thread::yield_now();
            }
        }
    }

    /// Internal event execution with panic isolation
    fn process_event(&self, event: Arc<Event>) {
        let subscribers = self.subscribers.lock().unwrap().clone();

        for subscriber in subscribers {
            let event_clone = event.clone();

            let result = std::panic::catch_unwind(|| {
                subscriber.handle(event_clone);
            });

            if result.is_err() {
                eprintln!("Subscriber panic isolated");
            }
        }
    }
}