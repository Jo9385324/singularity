use std::collections::HashMap;
use crate::identity::account::Account;

/// Identity Persistent Storage Abstraction
pub struct IdentityStorage {
    accounts: HashMap<String, Account>,
}

impl IdentityStorage {
    pub fn new() -> Self {
        Self {
            accounts: HashMap::new(),
        }
    }

    /// Save identity account
    pub fn save_account(&mut self, account: Account) {
        self.accounts.insert(account.uuid.clone(), account);
    }

    /// Load identity account by uuid
    pub fn load_account(&self, uuid: &str) -> Option<&Account> {
        self.accounts.get(uuid)
    }

    /// Remove identity account
    pub fn remove_account(&mut self, uuid: &str) {
        self.accounts.remove(uuid);
    }

    /// List all accounts
    pub fn list_accounts(&self) -> Vec<&Account> {
        self.accounts.values().collect()
    }
}