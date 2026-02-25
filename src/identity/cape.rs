use std::path::PathBuf;
use crate::identity::account::Account;

/// Cape Manager
pub struct CapeManager;

impl CapeManager {
    /// Set cape path for account
    pub fn set_cape(account: &mut Account, path: PathBuf) {
        account.cape_path = Some(path.to_string_lossy().to_string());
    }

    /// Remove cape from account
    pub fn remove_cape(account: &mut Account) {
        account.cape_path = None;
    }

    /// Check cape existence
    pub fn has_cape(account: &Account) -> bool {
        account.cape_path.is_some()
    }
}