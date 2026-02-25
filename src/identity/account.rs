use std::sync::Arc;

/// Identity Account Type
#[derive(Debug, Clone)]
pub enum AccountType {
    Local,
    Official,
}

/// Identity Account Core Model
#[derive(Debug, Clone)]
pub struct Account {
    pub uuid: String,
    pub username: String,
    pub account_type: AccountType,
    pub skin_path: Option<String>,
    pub cape_path: Option<String>,
}

impl Account {
    pub fn new(
        uuid: String,
        username: String,
        account_type: AccountType,
    ) -> Self {
        Self {
            uuid,
            username,
            account_type,
            skin_path: None,
            cape_path: None,
        }
    }
}