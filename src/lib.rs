//! SigmaOS display manager for session management.

#![forbid(unsafe_code)]

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use thiserror::Error;
use tracing::{debug, info, warn};

/// Errors that can occur in display management.
#[derive(Debug, Error)]
pub enum DisplayError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Invalid display configuration: {0}")]
    InvalidConfig(String),
    #[error("Session not found: {0}")]
    SessionNotFound(String),
    #[error("User not found: {0}")]
    UserNotFound(String),
}

/// Display session type.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SessionType {
    Wayland,
    X11,
    Console,
}

/// Display session status.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SessionStatus {
    Active,
    Inactive,
    Starting,
    Stopping,
}

/// Display session configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisplaySession {
    pub id: String,
    pub user: String,
    pub session_type: SessionType,
    pub status: SessionStatus,
    pub command: String,
    pub desktop_environment: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl DisplaySession {
    /// Creates a new display session.
    pub fn new(user: String, session_type: SessionType, command: String) -> Self {
        let now = Utc::now();
        Self {
            // Nanosecond timestamp — second-resolution ids collide when
            // two sessions are created within the same second.
            id: format!(
                "session-{}-{:09}",
                now.timestamp(),
                now.timestamp_subsec_nanos()
            ),
            user,
            session_type,
            status: SessionStatus::Inactive,
            command,
            desktop_environment: "default".to_string(),
            created_at: now,
            updated_at: now,
        }
    }

    /// Sets the desktop environment.
    pub fn set_desktop_environment(&mut self, env: String) {
        self.desktop_environment = env;
        self.updated_at = Utc::now();
    }

    /// Changes session status.
    pub fn set_status(&mut self, status: SessionStatus) {
        self.status = status;
        self.updated_at = Utc::now();
    }

    /// Checks if session is active.
    pub fn is_active(&self) -> bool {
        self.status == SessionStatus::Active
    }
}

/// Display manager configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisplayConfig {
    pub default_session: String,
    pub sessions: HashMap<String, DisplaySession>,
    pub greeter: GreeterConfig,
    pub autologin_user: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl DisplayConfig {
    /// Creates a new display configuration.
    pub fn new() -> Self {
        let now = Utc::now();
        Self {
            default_session: "wayland".to_string(),
            sessions: HashMap::new(),
            greeter: GreeterConfig::new(),
            autologin_user: None,
            created_at: now,
            updated_at: now,
        }
    }

    /// Adds a session.
    pub fn add_session(&mut self, session: DisplaySession) -> Result<(), DisplayError> {
        if session.user.is_empty() {
            return Err(DisplayError::InvalidConfig("user cannot be empty".into()));
        }
        self.sessions.insert(session.id.clone(), session);
        self.updated_at = Utc::now();
        Ok(())
    }

    /// Removes a session.
    pub fn remove_session(&mut self, session_id: &str) -> Result<bool, DisplayError> {
        let removed = self.sessions.remove(session_id).is_some();
        if removed {
            self.updated_at = Utc::now();
        }
        Ok(removed)
    }

    /// Gets a session by ID.
    pub fn get_session(&self, session_id: &str) -> Option<&DisplaySession> {
        self.sessions.get(session_id)
    }

    /// Gets a mutable session by ID.
    pub fn get_session_mut(&mut self, session_id: &str) -> Option<&mut DisplaySession> {
        self.sessions.get_mut(session_id)
    }

    /// Lists all sessions.
    pub fn list_sessions(&self) -> Vec<&DisplaySession> {
        self.sessions.values().collect()
    }

    /// Lists active sessions.
    pub fn list_active_sessions(&self) -> Vec<&DisplaySession> {
        self.sessions.values().filter(|s| s.is_active()).collect()
    }

    /// Sets default session type.
    pub fn set_default_session(&mut self, session_type: String) {
        self.default_session = session_type;
        self.updated_at = Utc::now();
    }

    /// Sets autologin user.
    pub fn set_autologin_user(&mut self, user: String) {
        self.autologin_user = Some(user);
        self.updated_at = Utc::now();
    }

    /// Clears autologin user.
    pub fn clear_autologin_user(&mut self) {
        self.autologin_user = None;
        self.updated_at = Utc::now();
    }

    /// Gets autologin user.
    pub fn get_autologin_user(&self) -> Option<&str> {
        self.autologin_user.as_deref()
    }

    /// Serializes to JSON.
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    /// Deserializes from JSON.
    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(s)
    }
}

impl Default for DisplayConfig {
    fn default() -> Self {
        Self::new()
    }
}

/// Greeter configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GreeterConfig {
    pub theme: String,
    pub background: String,
    pub show_user_list: bool,
    pub allow_user_switching: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl GreeterConfig {
    /// Creates a new greeter configuration.
    pub fn new() -> Self {
        let now = Utc::now();
        Self {
            theme: "default".to_string(),
            background: "default".to_string(),
            show_user_list: true,
            allow_user_switching: true,
            created_at: now,
            updated_at: now,
        }
    }

    /// Sets the greeter theme.
    pub fn set_theme(&mut self, theme: String) {
        self.theme = theme;
        self.updated_at = Utc::now();
    }

    /// Sets the greeter background.
    pub fn set_background(&mut self, background: String) {
        self.background = background;
        self.updated_at = Utc::now();
    }

    /// Sets whether to show user list.
    pub fn set_show_user_list(&mut self, show: bool) {
        self.show_user_list = show;
        self.updated_at = Utc::now();
    }

    /// Sets whether to allow user switching.
    pub fn set_allow_user_switching(&mut self, allow: bool) {
        self.allow_user_switching = allow;
        self.updated_at = Utc::now();
    }
}

impl Default for GreeterConfig {
    fn default() -> Self {
        Self::new()
    }
}

/// Display manager for session management.
pub struct DisplayManager {
    pub config: DisplayConfig,
    pub config_path: PathBuf,
}

impl DisplayManager {
    /// Creates a new display manager.
    pub fn new(config_path: PathBuf) -> Result<Self, DisplayError> {
        let config = if config_path.exists() {
            debug!("Loading display config from {:?}", config_path);
            let content = fs::read_to_string(&config_path)?;
            DisplayConfig::from_json(&content)?
        } else {
            debug!("Creating new display config at {:?}", config_path);
            DisplayConfig::new()
        };

        info!(
            "DisplayManager initialized with {} sessions",
            config.sessions.len()
        );
        Ok(Self {
            config,
            config_path,
        })
    }

    /// Saves the current configuration.
    pub fn save(&self) -> Result<(), DisplayError> {
        if let Some(parent) = self.config_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = self.config.to_json()?;
        // Write via temp file + rename so a crash can't leave a
        // truncated config behind.
        let tmp = self.config_path.with_extension("json.tmp");
        fs::write(&tmp, json)?;
        fs::rename(&tmp, &self.config_path)?;
        debug!("Display config saved to {:?}", self.config_path);
        Ok(())
    }

    /// Adds a new session.
    pub fn add_session(&mut self, session: DisplaySession) -> Result<(), DisplayError> {
        debug!("Adding session: {} for user: {}", session.id, session.user);
        self.config.add_session(session)?;
        Ok(())
    }

    /// Removes a session.
    pub fn remove_session(&mut self, session_id: &str) -> Result<bool, DisplayError> {
        debug!("Removing session: {}", session_id);
        self.config.remove_session(session_id)
    }

    /// Gets a session by ID.
    pub fn get_session(&self, session_id: &str) -> Option<&DisplaySession> {
        self.config.get_session(session_id)
    }

    /// Gets a mutable session by ID.
    pub fn get_session_mut(&mut self, session_id: &str) -> Option<&mut DisplaySession> {
        self.config.get_session_mut(session_id)
    }

    /// Lists all sessions.
    pub fn list_sessions(&self) -> Vec<&DisplaySession> {
        self.config.list_sessions()
    }

    /// Lists active sessions.
    pub fn list_active_sessions(&self) -> Vec<&DisplaySession> {
        self.config.list_active_sessions()
    }

    /// Sets default session type.
    pub fn set_default_session(&mut self, session_type: String) {
        self.config.set_default_session(session_type);
    }

    /// Sets autologin user.
    pub fn set_autologin_user(&mut self, user: String) {
        self.config.set_autologin_user(user);
    }

    /// Clears autologin user.
    pub fn clear_autologin_user(&mut self) {
        self.config.clear_autologin_user();
    }

    /// Gets autologin user.
    pub fn get_autologin_user(&self) -> Option<&str> {
        self.config.get_autologin_user()
    }

    /// Configures greeter.
    pub fn configure_greeter(&mut self, theme: String, background: String) {
        self.config.greeter.set_theme(theme);
        self.config.greeter.set_background(background);
    }

    /// Starts a session.
    pub fn start_session(&mut self, session_id: &str) -> Result<(), DisplayError> {
        if let Some(session) = self.config.get_session_mut(session_id) {
            info!("Starting session {} for user {}", session_id, session.user);
            session.set_status(SessionStatus::Starting);
            Ok(())
        } else {
            warn!("Failed to start session {}: not found", session_id);
            Err(DisplayError::SessionNotFound(session_id.to_string()))
        }
    }

    /// Stops a session.
    pub fn stop_session(&mut self, session_id: &str) -> Result<(), DisplayError> {
        if let Some(session) = self.config.get_session_mut(session_id) {
            info!("Stopping session {} for user {}", session_id, session.user);
            session.set_status(SessionStatus::Stopping);
            Ok(())
        } else {
            warn!("Failed to stop session {}: not found", session_id);
            Err(DisplayError::SessionNotFound(session_id.to_string()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_display_session_creation() {
        let session = DisplaySession::new(
            "testuser".to_string(),
            SessionType::Wayland,
            "start-hyprland".to_string(),
        );
        assert_eq!(session.user, "testuser");
        assert_eq!(session.session_type, SessionType::Wayland);
        assert!(!session.is_active());
    }

    #[test]
    fn test_display_config_creation() {
        let config = DisplayConfig::new();
        assert_eq!(config.default_session, "wayland");
        assert_eq!(config.sessions.len(), 0);
        assert!(config.autologin_user.is_none());
    }

    #[test]
    fn test_add_session() {
        let mut config = DisplayConfig::new();
        let session = DisplaySession::new(
            "testuser".to_string(),
            SessionType::Wayland,
            "start-hyprland".to_string(),
        );
        let session_id = session.id.clone();
        config.add_session(session).unwrap();
        assert_eq!(config.sessions.len(), 1);
        assert!(config.get_session(&session_id).is_some());
    }

    #[test]
    fn test_remove_session() {
        let mut config = DisplayConfig::new();
        let session = DisplaySession::new(
            "testuser".to_string(),
            SessionType::Wayland,
            "start-hyprland".to_string(),
        );
        let session_id = session.id.clone();
        config.add_session(session).unwrap();
        assert_eq!(config.sessions.len(), 1);

        let removed = config.remove_session(&session_id).unwrap();
        assert!(removed);
        assert_eq!(config.sessions.len(), 0);
    }

    #[test]
    fn test_set_autologin_user() {
        let mut config = DisplayConfig::new();
        config.set_autologin_user("testuser".to_string());
        assert_eq!(config.get_autologin_user(), Some("testuser"));

        config.clear_autologin_user();
        assert!(config.get_autologin_user().is_none());
    }

    #[test]
    fn test_display_manager_creation() {
        let temp_dir = tempdir().unwrap();
        let config_path = temp_dir.path().join("display.json");
        let manager = DisplayManager::new(config_path).unwrap();
        assert_eq!(manager.config.sessions.len(), 0);
    }

    #[test]
    fn test_start_stop_session() {
        let temp_dir = tempdir().unwrap();
        let config_path = temp_dir.path().join("display.json");
        let mut manager = DisplayManager::new(config_path).unwrap();

        let session = DisplaySession::new(
            "testuser".to_string(),
            SessionType::Wayland,
            "start-hyprland".to_string(),
        );
        let session_id = session.id.clone();
        manager.add_session(session).unwrap();

        manager.start_session(&session_id).unwrap();
        assert_eq!(
            manager.get_session(&session_id).unwrap().status,
            SessionStatus::Starting
        );

        manager.stop_session(&session_id).unwrap();
        assert_eq!(
            manager.get_session(&session_id).unwrap().status,
            SessionStatus::Stopping
        );
    }

    #[test]
    fn test_session_ids_are_unique() {
        // Two sessions created back-to-back must not collide —
        // second-resolution ids previously overwrote each other.
        let a = DisplaySession::new("u".into(), SessionType::Wayland, "cmd".into());
        let b = DisplaySession::new("u".into(), SessionType::Wayland, "cmd".into());
        assert_ne!(a.id, b.id);
    }

    #[test]
    fn test_greeter_configuration() {
        let mut config = DisplayConfig::new();
        config.greeter.set_theme("dark".to_string());
        config.greeter.set_background("/path/to/bg.jpg".to_string());
        assert_eq!(config.greeter.theme, "dark");
        assert_eq!(config.greeter.background, "/path/to/bg.jpg");
    }
}
