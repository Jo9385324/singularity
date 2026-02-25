use std::sync::Arc;
use crate::identity::account::Account;

/// Identity Runtime Manager
pub struct IdentityManager {
    current_account: Option<Account>,
}

impl IdentityManager {
    pub fn new() -> Self {
        Self {
            current_account: None,
        }
    }

    pub fn set_current_account(&mut self, account: Account) {
        self.current_account = Some(account);
    }

    pub fn current_account(&self) -> Option<&Account> {
        self.current_account.as_ref()
    }
}