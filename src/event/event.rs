use std::fmt;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

/// === Event Identity ===

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EventId(pub u64);

impl EventId {
    pub fn new() -> Self {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos() as u64;

        Self(now ^ rand::random::<u64>())
    }
}

/// === System Modules ===

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ModuleId {
    Kernel,
    Scheduler,
    IdentityManager,
    InstanceManager,
    ContentManager,
    AICore,
    UIEngine,
    StorageEngine,
    NetworkEngine,
    SecurityLayer,
    ObservabilityLayer,
    PluginSystem,
}

/// === Event Priority ===

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EventPriority {
    Background = 0,
    Low = 1,
    Normal = 2,
    High = 3,
    Critical = 4,
}

/// === Domain Event Categories ===

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EventType {
    System,
    Identity,
    Instance,
    Content,
    AI,
    UI,
    Storage,
    Network,
}

/// === Domain Payloads ===

#[derive(Debug, Clone)]
pub enum SystemEvent {
    Boot,
    Shutdown,
    PanicDetected,
    IntegrityViolation,
    SubscriberFailed,
}

#[derive(Debug, Clone)]
pub enum IdentityEvent {
    AccountCreated { account_id: String },
    IdentitySwitched { from: String, to: String },
    SkinUpdated { account_id: String, path: String },
    CapeUpdated { account_id: String, path: String },
}

#[derive(Debug, Clone)]
pub enum InstanceEvent {
    InstanceCreated { instance_id: String },
    InstanceDeleted { instance_id: String },
    InstanceLaunched { instance_id: String },
    InstanceCrashed { instance_id: String },
    SnapshotCreated { instance_id: String },
    SnapshotRestored { instance_id: String },
}

#[derive(Debug, Clone)]
pub enum ContentEvent {
    ModInstalled { name: String },
    ModRemoved { name: String },
    ConflictDetected { a: String, b: String },
    BlueprintBuilt { blueprint_id: String },
}

#[derive(Debug, Clone)]
pub enum AIEvent {
    StabilityAnalyzed,
    OptimizationApplied,
    PredictionGenerated,
}

#[derive(Debug, Clone)]
pub enum UIEvent {
    RefreshRequested,
    ThemeChanged,
    SceneUpdated,
}

#[derive(Debug, Clone)]
pub enum StorageEvent {
    SnapshotSaved,
    SnapshotLoaded,
}

#[derive(Debug, Clone)]
pub enum NetworkEvent {
    DownloadStarted,
    DownloadCompleted,
    DownloadFailed,
}

/// === Payload Root ===

#[derive(Debug, Clone)]
pub enum EventPayload {
    System(SystemEvent),
    Identity(IdentityEvent),
    Instance(InstanceEvent),
    Content(ContentEvent),
    AI(AIEvent),
    UI(UIEvent),
    Storage(StorageEvent),
    Network(NetworkEvent),
}

/// === Core Event Structure ===

#[derive(Clone)]
pub struct Event {
    pub id: EventId,
    pub event_type: EventType,
    pub priority: EventPriority,
    pub timestamp: u128,
    pub source: ModuleId,
    pub correlation_id: Option<EventId>,
    pub payload: Arc<EventPayload>,
}

impl Event {
    pub fn new(
        event_type: EventType,
        priority: EventPriority,
        source: ModuleId,
        payload: EventPayload,
        correlation_id: Option<EventId>,
    ) -> Self {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();

        Self {
            id: EventId::new(),
            event_type,
            priority,
            timestamp,
            source,
            correlation_id,
            payload: Arc::new(payload),
        }
    }
}

/// === Display Implementation ===

impl fmt::Debug for Event {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Event")
            .field("id", &self.id.0)
            .field("type", &self.event_type)
            .field("priority", &self.priority)
            .field("timestamp", &self.timestamp)
            .field("source", &self.source)
            .finish()
    }
}