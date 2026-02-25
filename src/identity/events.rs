use std::sync::Arc;

use crate::event::bus::EventBus;
use crate::event::event::{
    Event,
    EventPayload,
    EventPriority,
    EventType,
    IdentityEvent,
    ModuleId,
};
use crate::identity::account::Account;

pub struct IdentityEvents;

impl IdentityEvents {
    pub fn account_created(bus: &EventBus, account: &Account) {
        let event = Event::new(
            EventType::Identity,
            EventPriority::Normal,
            ModuleId::IdentityManager,
            EventPayload::Identity(
                IdentityEvent::AccountCreated {
                    account_id: account.uuid.clone(),
                },
            ),
            None,
        );

        bus.publish(std::sync::Arc::new(event));
    }
}