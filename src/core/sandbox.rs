use std::sync::{Arc, RwLock};
use std::collections::HashSet;

/// Runtime Security Permissions
#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub enum SandboxPermission {
    FileRead,
    FileWrite,
    NetworkAccess,
    ProcessSpawn,
    MemoryAccess,
}

/// Sandbox Execution Context
pub struct SandboxContext {
    allowed: RwLock<HashSet<SandboxPermission>>,
}

impl SandboxContext {

    pub fn new() -> Self {
        Self {
            allowed: RwLock::new(HashSet::new()),
        }
    }

    /// Allow permission in runtime sandbox
    pub fn allow(&self, permission: SandboxPermission) {
        self.allowed.write().unwrap().insert(permission);
    }

    /// Check permission
    pub fn check(&self, permission: &SandboxPermission) -> bool {
        self.allowed.read().unwrap().contains(permission)
    }

    /// Load default safe policy (Launcher Safe Mode)
    pub fn load_default_policy(&self) {
        let mut guard = self.allowed.write().unwrap();

        guard.insert(SandboxPermission::FileRead);
        guard.insert(SandboxPermission::FileWrite);
        guard.insert(SandboxPermission::ProcessSpawn);
    }
}