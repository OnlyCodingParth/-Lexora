use crate::app::windows::{
    emit_panel_state, hide_panel, show_main_window, show_panel,
};
use crate::error::AppError;
use crate::gemini::client::{lookup_english_word, verify_api_key_with_model};
use crate::gemini::models::{
    validate_free_tier_model, GeminiConfigStatus, WordLookupResult, VERIFIED_FREE_TIER_MODELS,
};
use crate::security::keyring::{
    delete_api_key as keyring_delete_api_key, get_api_key_status as keyring_get_api_key_status,
    read_api_key, save_api_key as keyring_save_api_key, validate_api_key_input, ApiKeyStatus,
};
use crate::security::auth::{
    authorize_secret, change_password, lock, record_activity, security_status,
    set_timeout, setup_master_password, unlock,
};
use crate::state::{
    AppState, MainStateSnapshot, MainTab, PanelMode, PanelStateSnapshot,
    ShortcutRegistrationStatus,
};
use tauri::{AppHandle, State};
use tauri_plugin_clipboard_manager::ClipboardExt;

#[tauri::command]
pub fn get_security_status(
    state: State<'_, AppState>,
) -> crate::security::auth::SecurityStatus {
    security_status(&state)
}

#[tauri::command]
pub fn setup_master_password(
    state: State<'_, AppState>,
    password: String,
    confirmation: String,
) -> Result<(), AppError> {
    setup_master_password(&state, &password, &confirmation)
}

#[tauri::command]
pub fn unlock_lexora(state: State<'_, AppState>, password: String) -> Result<(), AppError> {
    unlock(&state, &password)
}

#[tauri::command]
pub fn change_master_password(
    state: State<'_, AppState>,
    current_password: String,
    new_password: String,
    confirmation: String,
) -> Result<(), AppError> {
    change_password(&state, &current_password, &new_password, &confirmation)
}

#[tauri::command]
pub fn lock_lexora(state: State<'_, AppState>) -> Result<(), AppError> {
    lock(&state)
}

#[tauri::command]
pub fn authorize_secret_access(
    state: State<'_, AppState>,
    password: String,
) -> Result<(), AppError> {
    authorize_secret(&state, &password)
}

#[tauri::command]
pub fn set_inactivity_timeout(
    state: State<'_, AppState>,
    timeout_seconds: u64,
) -> Result<u64, AppError> {
    set_timeout(&state, timeout_seconds)
}

#[tauri::command]
pub fn record_user_activity(state: State<'_, AppState>) -> Result<(), AppError> {
    record_activity(&state)
}

#[tauri::command]
pub fn get_panel_state(state: State<'_, AppState>) -> Result<PanelStateSnapshot, AppError> {
    let mode = *state.panel_mode.lock().map_err(|_| AppError::StateLock)?;
    let hold_active = *state.hold_active.lock().map_err(|_| AppError::StateLock)?;
    let active_voice_mode = *state
        .active_voice_mode
        .lock()
        .map_err(|_| AppError::StateLock)?;

    Ok(PanelStateSnapshot {
        mode,
        hold_active,
        active_voice_mode,
    })
}

#[tauri::command]
pub fn set_panel_mode(
    app: AppHandle,
    mode: PanelMode,
) -> Result<PanelStateSnapshot, AppError> {
    show_panel(&app, mode)?;
    emit_panel_state(&app)
}

#[tauri::command]
pub fn hide_panel_window(app: AppHandle) -> Result<(), AppError> {
    hide_panel(&app)
}

#[tauri::command]
pub fn open_main_window(app: AppHandle, tab: MainTab) -> Result<(), AppError> {
    show_main_window(&app, tab)
}

#[tauri::command]
pub fn get_main_state(state: State<'_, AppState>) -> Result<MainStateSnapshot, AppError> {
    let tab = *state.main_tab.lock().map_err(|_| AppError::StateLock)?;
    Ok(MainStateSnapshot { tab })
}

#[tauri::command]
pub fn get_shortcut_statuses(
    state: State<'_, AppState>,
) -> Result<Vec<ShortcutRegistrationStatus>, AppError> {
    let statuses = state
        .shortcut_statuses
        .lock()
        .map_err(|_| AppError::StateLock)?
        .clone();
    Ok(statuses)
}

#[tauri::command]
pub fn get_api_key_status() -> Result<ApiKeyStatus, AppError> {
    keyring_get_api_key_status()
}

#[tauri::command]
pub fn save_api_key(api_key: String) -> Result<ApiKeyStatus, AppError> {
    keyring_save_api_key(&api_key)
}

#[tauri::command]
pub fn delete_api_key() -> Result<ApiKeyStatus, AppError> {
    keyring_delete_api_key()
}

#[tauri::command]
pub fn get_gemini_config(state: State<'_, AppState>) -> Result<GeminiConfigStatus, AppError> {
    let selected_model = state
        .selected_model
        .lock()
        .map_err(|_| AppError::StateLock)?
        .clone();

    Ok(GeminiConfigStatus {
        selected_model,
        available_models: VERIFIED_FREE_TIER_MODELS.to_vec(),
    })
}

#[tauri::command]
pub fn set_gemini_model(
    state: State<'_, AppState>,
    model_id: String,
) -> Result<GeminiConfigStatus, AppError> {
    let validated = validate_free_tier_model(&model_id)?;
    {
        let mut selected = state
            .selected_model
            .lock()
            .map_err(|_| AppError::StateLock)?;
        *selected = validated.clone();
    }

    Ok(GeminiConfigStatus {
        selected_model: validated,
        available_models: VERIFIED_FREE_TIER_MODELS.to_vec(),
    })
}

#[tauri::command]
pub async fn test_gemini_connection(
    state: State<'_, AppState>,
    api_key_override: Option<String>,
) -> Result<String, AppError> {
    let key = match api_key_override {
        Some(raw) if !raw.trim().is_empty() => validate_api_key_input(&raw)?,
        _ => read_api_key()?,
    };

    let model = state
        .selected_model
        .lock()
        .map_err(|_| AppError::StateLock)?
        .clone();

    verify_api_key_with_model(&key, &model).await?;
    Ok(model)
}

#[tauri::command]
pub async fn lookup_word(
    state: State<'_, AppState>,
    word: String,
) -> Result<WordLookupResult, AppError> {
    let key = read_api_key()?;
    let model = state
        .selected_model
        .lock()
        .map_err(|_| AppError::StateLock)?
        .clone();

    lookup_english_word(&key, &model, &word).await
}

#[tauri::command]
pub fn copy_to_clipboard(app: AppHandle, text: String) -> Result<(), AppError> {
    if text.is_empty() {
        return Err(AppError::Validation("Nothing to copy.".to_string()));
    }
    app.clipboard()
        .write_text(text)
        .map_err(|err| AppError::Clipboard(err.to_string()))
}

#[tauri::command]
pub fn quit_app(app: AppHandle) {
    app.exit(0);
}
