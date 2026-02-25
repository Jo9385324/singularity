use crate::identity::account::{Account, AccountType};

/// Official Identity Provider (Microsoft-style profile)
pub struct OfficialIdentity;

impl OfficialIdentity {
    /// Create official account profile
    pub fn create(uuid: String, username: String) -> Account {
        Account::new(uuid, username, AccountType::Official)
    }
}