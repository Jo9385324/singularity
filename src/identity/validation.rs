use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

/// Represents authenticated Minecraft user profile
#[derive(Debug, Clone)]
pub struct UserProfile {
    pub uuid: String,
    pub username: String,
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub skin_url: Option<String>,
    pub cape_url: Option<String>,
    pub expires_at: Option<u64>,
}

/// Unified authentication interface used by entire system
pub trait AuthService: Send + Sync {
    fn login_offline(&self, username: &str) -> Result<UserProfile, String>;
    fn login_microsoft(&self, oauth_code: &str) -> Result<UserProfile, String>;
    fn refresh(&self, uuid: &str) -> Result<UserProfile, String>;
    fn validate(&self, uuid: &str) -> bool;
    fn logout(&self, uuid: &str);
    fn active_profile(&self) -> Option<UserProfile>;
}

/// Concrete authentication manager
pub struct AuthManager {
    profiles: Arc<Mutex<HashMap<String, UserProfile>>>,
    active_uuid: Arc<Mutex<Option<String>>>,
}

impl AuthManager {
    pub fn new() -> Self {
        Self {
            profiles: Arc::new(Mutex::new(HashMap::new())),
            active_uuid: Arc::new(Mutex::new(None)),
        }
    }

    fn now_epoch() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs()
    }

    fn generate_offline_uuid(username: &str) -> String {
        format!("offline-{}", username)
    }

    fn generate_token(prefix: &str) -> String {
        format!("{}_{}", prefix, Self::now_epoch())
    }

    fn set_active(&self, uuid: &str) {
        *self.active_uuid.lock().unwrap() = Some(uuid.to_string());
    }

    fn store_profile(&self, profile: UserProfile) {
        self.profiles
            .lock()
            .unwrap()
            .insert(profile.uuid.clone(), profile);
    }

    fn get_profile(&self, uuid: &str) -> Option<UserProfile> {
        self.profiles.lock().unwrap().get(uuid).cloned()
    }
}

impl AuthService for AuthManager {

    fn login_offline(&self, username: &str) -> Result<UserProfile, String> {
        if username.trim().is_empty() {
            return Err("Username cannot be empty".into());
        }

        let uuid = Self::generate_offline_uuid(username);

        let profile = UserProfile {
            uuid: uuid.clone(),
            username: username.into(),
            access_token: Self::generate_token("offline_token"),
            refresh_token: None,
            skin_url: None,
            cape_url: None,
            expires_at: None,
        };

        self.store_profile(profile.clone());
        self.set_active(&uuid);

        Ok(profile)
    }

    fn login_microsoft(&self, oauth_code: &str) -> Result<UserProfile, String> {
        if oauth_code.trim().is_empty() {
            return Err("OAuth code missing".into());
        }

        // Здесь будет интеграция с network/api
        // Сейчас создаём корректную сессионную модель

        let uuid = format!("ms-{}", oauth_code);

        let profile = UserProfile {
            uuid: uuid.clone(),
            username: "MicrosoftUser".into(),
            access_token: Self::generate_token("ms_access"),
            refresh_token: Some(Self::generate_token("ms_refresh")),
            skin_url: Some("https://textures.minecraft.net/skin.png".into()),
            cape_url: None,
            expires_at: Some(Self::now_epoch() + 3600),
        };

        self.store_profile(profile.clone());
        self.set_active(&uuid);

        Ok(profile)
    }

    fn refresh(&self, uuid: &str) -> Result<UserProfile, String> {
        let mut profile = match self.get_profile(uuid) {
            Some(p) => p,
            None => return Err("Profile not found".into()),
        };

        if profile.refresh_token.is_none() {
            return Err("Refresh token not available".into());
        }

        profile.access_token = Self::generate_token("refreshed");
        profile.expires_at = Some(Self::now_epoch() + 3600);

        self.store_profile(profile.clone());

        Ok(profile)
    }

    fn validate(&self, uuid: &str) -> bool {
        if let Some(profile) = self.get_profile(uuid) {
            if let Some(exp) = profile.expires_at {
                return Self::now_epoch() < exp;
            }
            return true; // offline account
        }
        false
    }

    fn logout(&self, uuid: &str) {
        self.profiles.lock().unwrap().remove(uuid);

        let mut active = self.active_uuid.lock().unwrap();
        if active.as_deref() == Some(uuid) {
            *active = None;
        }
    }

    fn active_profile(&self) -> Option<UserProfile> {
        if let Some(uuid) = self.active_uuid.lock().unwrap().clone() {
            self.get_profile(&uuid)
        } else {
            None
        }
    }
}