use crate::identity::account::{Account, AccountType};

/// Local Identity Provider
pub struct LocalIdentity;

impl LocalIdentity {
    /// Create local offline account
    pub fn create(uuid: String, username: String) -> Account {
        Account::new(uuid, username, AccountType::Local)
    }
}