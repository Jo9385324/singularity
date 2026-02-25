use std::path::PathBuf;
use crate::identity::account::Account;

/// Skin Manager
pub struct SkinManager;

impl SkinManager {
    /// Set skin path for account
    pub fn set_skin(account: &mut Account, path: PathBuf) {
        account.skin_path = Some(path.to_string_lossy().to_string());
    }

    /// Remove skin from account
    pub fn remove_skin(account: &mut Account) {
        account.skin_path = None;
    }

    /// Check skin existence
    pub fn has_skin(account: &Account) -> bool {
        account.skin_path.is_some()
    }
}