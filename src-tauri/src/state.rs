use crate::gemini::models::DEFAULT_GEMINI_MODEL;
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use zeroize::Zeroizing;

use crate::crypto::KEY_LENGTH;

/// Active mode displayed inside the floating panel window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PanelMode {
    Lookup,
    MarathiToEnglish,
    EnglishToMarathi,
}

/// Active view inside the main utility window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MainTab {
    Vocabulary,
    History,
    Settings,
}

/// Registration status for a single global shortcut.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShortcutRegistrationStatus {
    pub id: &'static str,
    pub accelerator: &'static str,
    pub action: &'static str,
    pub registered: bool,
    pub fallback_active: bool,
    pub error: Option<String>,
}

/// Snapshot of the floating panel's current state (prevents mount-time event races).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PanelStateSnapshot {
    pub mode: PanelMode,
    pub hold_active: bool,
    pub active_voice_mode: Option<PanelMode>,
}

/// Snapshot of the main window's current navigation tab.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MainStateSnapshot {
    pub tab: MainTab,
}

pub struct SessionKeys {
    pub vault_key: Zeroizing<[u8; KEY_LENGTH]>,
    pub secret_key: Zeroizing<[u8; KEY_LENGTH]>,
}

pub struct SessionState {
    pub unlocked: bool,
    pub secret_authorized_until: Option<Instant>,
    pub last_activity: Instant,
    pub timeout_seconds: u64,
    pub keys: Option<SessionKeys>,
}

impl Default for SessionState {
    fn default() -> Self {
        Self {
            unlocked: false,
            secret_authorized_until: None,
            last_activity: Instant::now(),
            timeout_seconds: 90,
            keys: None,
        }
    }
}

/// Shared application state managed by Tauri.
pub struct AppState {
    pub panel_mode: Mutex<PanelMode>,
    pub main_tab: Mutex<MainTab>,
    pub hold_active: Mutex<bool>,
    pub active_voice_mode: Mutex<Option<PanelMode>>,
    pub shortcut_statuses: Mutex<Vec<ShortcutRegistrationStatus>>,
    pub selected_model: Mutex<String>,
    pub session: Mutex<SessionState>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            panel_mode: Mutex::new(PanelMode::Lookup),
            main_tab: Mutex::new(MainTab::Settings),
            hold_active: Mutex::new(false),
            active_voice_mode: Mutex::new(None),
            shortcut_statuses: Mutex::new(Vec::new()),
            selected_model: Mutex::new(DEFAULT_GEMINI_MODEL.to_string()),
            session: Mutex::new(SessionState::default()),
        }
    }
}

pub fn session_snapshot(state: &AppState) -> (bool, bool, u64) {
    let Ok(mut guard) = state.session.lock() else {
        return (false, false, 90);
    };
    let now = Instant::now();
    let secret_authorized = guard
        .secret_authorized_until
        .map(|until| until > now)
        .unwrap_or(false);
    if guard.unlocked && now.duration_since(guard.last_activity)
        > Duration::from_secs(guard.timeout_seconds)
    {
        guard.unlocked = false;
        guard.secret_authorized_until = None;
        guard.keys = None;
    }
    (guard.unlocked, secret_authorized, guard.timeout_seconds)
}
