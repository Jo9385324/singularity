use std::collections::HashSet;
use std::sync::{Arc, RwLock};

/// Runtime Permission Types
#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub enum Permission {
    FileRead,
    FileWrite,
    NetworkAccess,
    ProcessSpawn,
    MemoryAllocate,
}

/// Security Policy Engine
pub struct SecurityEngine {
    allowed_permissions: RwLock<HashSet<Permission>>,
}

impl SecurityEngine {
    /// Create security engine
    pub fn new() -> Self {
        Self {
            allowed_permissions: RwLock::new(HashSet::new()),
        }
    }

    /// Allow permission
    pub fn allow(&self, permission: Permission) {
        let mut guard = self.allowed_permissions.write().unwrap();
        guard.insert(permission);
    }

    /// Check permission runtime
    pub fn check(&self, permission: &Permission) -> bool {
        let guard = self.allowed_permissions.read().unwrap();
        guard.contains(permission)
    }

    /// Load default secure policy (Mode A safety baseline)
    pub fn load_default_policy(&self) {
        let mut guard = self.allowed_permissions.write().unwrap();

        guard.insert(Permission::FileRead);
        guard.insert(Permission::FileWrite);
    }
}