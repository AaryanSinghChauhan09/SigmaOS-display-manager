//! SigmaOS display manager (sddm/gdm/lightdm support).

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug)]
pub enum DisplayError { InvalidDisplay(String), }
impl fmt::Display for DisplayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self { Self::InvalidDisplay(e) => write!(f, "invalid display: {e}"), }
    }
}
impl std::error::Error for DisplayError {}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DisplaySession { pub id: String, pub user: String, pub session_type: String, }

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DisplayConfig { pub default_session: String, pub sessions: BTreeMap<String, DisplaySession> }

impl DisplayConfig {
    pub fn new() -> Self { Self { default_session: "sddm".to_string(), sessions: BTreeMap::new() } }
    pub fn add_session(&mut self, session: DisplaySession) -> Result<(), DisplayError> {
        if session.user.is_empty() { return Err(DisplayError::InvalidDisplay("user empty".into())); }
        self.sessions.insert(session.id.clone(), session);
        Ok(())
    }
    pub fn list_sessions(&self) -> Vec<&DisplaySession> { self.sessions.values().collect() }
    pub fn to_json(&self) -> Result<String, serde_json::Error> { serde_json::to_string_pretty(self) }
    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> { serde_json::from_str(s) }
}

#[cfg(test)]
mod tests { use super::*; #[test] fn test_add_session() { let mut cfg = DisplayConfig::new(); cfg.add_session(DisplaySession { id: "1".to_string(), user: "sigmaos".to_string(), session_type: "wayland".to_string() }).unwrap(); assert_eq!(cfg.list_sessions().len(), 1); } }
