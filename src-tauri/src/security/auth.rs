use crate::crypto::{
    decrypt, derive_master_key, encrypt, random_key, random_salt, CipherEnvelope, KEY_LENGTH,
};
use crate::error::AppError;
use crate::state::{AppState, SessionKeys};
use crate::storage::{atomic_write, ensure_available};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use zeroize::Zeroizing;

const AUTH_FILE: &str = "auth.json";
const VERIFIER: &[u8] = b"LEXORA_V2_MASTER_PASSWORD_VERIFIER";
const MIN_PASSWORD_LENGTH: usize = 12;
const DEFAULT_TIMEOUT_SECONDS: u64 = 90;
const SECRET_AUTHORIZATION_SECONDS: u64 = 300;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct AuthEnvelope {
    version: u8,
    salt: String,
    verifier: CipherEnvelope,
    vault_key: CipherEnvelope,
    secret_key: CipherEnvelope,
    timeout_seconds: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SecurityStatus {
    pub storage_available: bool,
    pub storage_root: String,
    pub configured: bool,
    pub unlocked: bool,
    pub secret_authorized: bool,
    pub timeout_seconds: u64,
    pub message: Option<String>,
}

pub fn auth_file() -> Result<PathBuf, AppError> {
    Ok(ensure_available()?.settings.join(AUTH_FILE))
}

fn read_envelope() -> Result<AuthEnvelope, AppError> {
    let path = auth_file()?;
    let bytes = fs::read(path).map_err(|err| {
        AppError::Authentication(format!("Unable to read Lexora authentication metadata: {err}"))
    })?;
    serde_json::from_slice(&bytes)
        .map_err(|err| AppError::Authentication(format!("Authentication metadata is invalid: {err}")))
}

fn validate_password(password: &str) -> Result<(), AppError> {
    if password.chars().count() < MIN_PASSWORD_LENGTH {
        return Err(AppError::Validation(format!(
            "The master password must contain at least {MIN_PASSWORD_LENGTH} characters."
        )));
    }
    if password.chars().any(char::is_control) {
        return Err(AppError::Validation(
            "The master password cannot contain control characters.".to_string(),
        ));
    }
    Ok(())
}

fn encode(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn decode<const N: usize>(value: &str) -> Result<[u8; N], AppError> {
    if value.len() != N * 2 {
        return Err(AppError::Authentication("Authentication metadata is invalid.".to_string()));
    }
    let mut result = [0u8; N];
    for (index, chunk) in value.as_bytes().chunks_exact(2).enumerate() {
        result[index] = u8::from_str_radix(
            std::str::from_utf8(chunk)
                .map_err(|_| AppError::Authentication("Authentication metadata is invalid.".to_string()))?,
            16,
        )
        .map_err(|_| AppError::Authentication("Authentication metadata is invalid.".to_string()))?;
    }
    Ok(result)
}

fn write_envelope(envelope: &AuthEnvelope) -> Result<(), AppError> {
    let path = auth_file()?;
    let data = serde_json::to_vec_pretty(envelope)
        .map_err(|err| AppError::Crypto(format!("Unable to serialize authentication metadata: {err}")))?;
    atomic_write(&path, &data)
}

fn unwrap_keys(
    envelope: &AuthEnvelope,
    password: &str,
) -> Result<(Zeroizing<[u8; KEY_LENGTH]>, Zeroizing<[u8; KEY_LENGTH]>), AppError> {
    validate_password(password)?;
    let salt = decode::<16>(&envelope.salt)?;
    let master_key = derive_master_key(password, &salt)?;
    let verifier = decrypt(&master_key, &envelope.verifier)?;
    if verifier != VERIFIER {
        return Err(AppError::AuthenticationFailed);
    }
    let vault = decrypt(&master_key, &envelope.vault_key)?;
    let secret = decrypt(&master_key, &envelope.secret_key)?;
    if vault.len() != KEY_LENGTH || secret.len() != KEY_LENGTH {
        return Err(AppError::Crypto("Wrapped vault keys have invalid lengths.".to_string()));
    }
    let mut vault_key = Zeroizing::new([0u8; KEY_LENGTH]);
    let mut secret_key = Zeroizing::new([0u8; KEY_LENGTH]);
    vault_key.copy_from_slice(&vault);
    secret_key.copy_from_slice(&secret);
    Ok((vault_key, secret_key))
}

pub fn is_configured() -> bool {
    auth_file().map(|path| path.is_file()).unwrap_or(false)
}

pub fn setup_master_password(state: &AppState, password: &str, confirmation: &str) -> Result<(), AppError> {
    validate_password(password)?;
    if password != confirmation {
        return Err(AppError::Validation("The master password confirmation does not match.".to_string()));
    }
    let path = auth_file()?;
    if path.exists() {
        return Err(AppError::Validation(
            "A Lexora master password is already configured.".to_string(),
        ));
    }

    let salt = random_salt();
    let master_key = derive_master_key(password, &salt)?;
    let vault_key = random_key();
    let secret_key = random_key();
    let envelope = AuthEnvelope {
        version: 1,
        salt: encode(&salt),
        verifier: encrypt(&master_key, VERIFIER)?,
        vault_key: encrypt(&master_key, vault_key.as_ref())?,
        secret_key: encrypt(&master_key, secret_key.as_ref())?,
        timeout_seconds: DEFAULT_TIMEOUT_SECONDS,
    };
    write_envelope(&envelope)?;
    set_unlocked(state, vault_key, secret_key, envelope.timeout_seconds)
}

pub fn unlock(state: &AppState, password: &str) -> Result<(), AppError> {
    let envelope = read_envelope()?;
    let (vault_key, secret_key) = unwrap_keys(&envelope, password)?;
    set_unlocked(state, vault_key, secret_key, envelope.timeout_seconds)
}

pub fn change_password(
    state: &AppState,
    current_password: &str,
    new_password: &str,
    confirmation: &str,
) -> Result<(), AppError> {
    validate_password(new_password)?;
    if new_password != confirmation {
        return Err(AppError::Validation("The new password confirmation does not match.".to_string()));
    }
    let old = read_envelope()?;
    let (vault_key, secret_key) = unwrap_keys(&old, current_password)?;
    let salt = random_salt();
    let master_key = derive_master_key(new_password, &salt)?;
    let updated = AuthEnvelope {
        version: old.version,
        salt: encode(&salt),
        verifier: encrypt(&master_key, VERIFIER)?,
        vault_key: encrypt(&master_key, vault_key.as_ref())?,
        secret_key: encrypt(&master_key, secret_key.as_ref())?,
        timeout_seconds: old.timeout_seconds,
    };
    write_envelope(&updated)?;
    set_unlocked(state, vault_key, secret_key, updated.timeout_seconds)
}

fn set_unlocked(
    state: &AppState,
    vault_key: Zeroizing<[u8; KEY_LENGTH]>,
    secret_key: Zeroizing<[u8; KEY_LENGTH]>,
    timeout_seconds: u64,
) -> Result<(), AppError> {
    crate::storage::db::initialize_foundation(vault_key.as_ref())?;
    let mut session = state.session.lock().map_err(|_| AppError::StateLock)?;
    session.unlocked = true;
    session.secret_authorized_until = None;
    session.last_activity = Instant::now();
    session.timeout_seconds = timeout_seconds.max(1);
    session.keys = Some(SessionKeys { vault_key, secret_key });
    Ok(())
}

pub fn lock(state: &AppState) -> Result<(), AppError> {
    let mut session = state.session.lock().map_err(|_| AppError::StateLock)?;
    session.unlocked = false;
    session.secret_authorized_until = None;
    session.keys = None;
    Ok(())
}

pub fn record_activity(state: &AppState) -> Result<(), AppError> {
    let mut session = state.session.lock().map_err(|_| AppError::StateLock)?;
    if session.unlocked {
        session.last_activity = Instant::now();
    }

    pub fn lock_if_inactive(state: &AppState) -> Result<bool, AppError> {
        let mut session = state.session.lock().map_err(|_| AppError::StateLock)?;
        if session.unlocked
            && Instant::now().duration_since(session.last_activity)
                >= Duration::from_secs(session.timeout_seconds)
        {
            session.unlocked = false;
            session.secret_authorized_until = None;
            session.keys = None;
            return Ok(true);
        }
        Ok(false)
    }
    Ok(())
}

pub fn authorize_secret(state: &AppState, password: &str) -> Result<(), AppError> {
    let envelope = read_envelope()?;
    let _ = unwrap_keys(&envelope, password)?;
    let mut session = state.session.lock().map_err(|_| AppError::StateLock)?;
    if !session.unlocked {
        return Err(AppError::Locked);
    }
    let now = Instant::now();
    session.secret_authorized_until = Some(now + Duration::from_secs(SECRET_AUTHORIZATION_SECONDS));
    session.last_activity = now;
    Ok(())
}

pub fn set_timeout(state: &AppState, timeout_seconds: u64) -> Result<u64, AppError> {
    if !(30..=3600).contains(&timeout_seconds) {
        return Err(AppError::Validation(
            "The inactivity timeout must be between 30 and 3600 seconds.".to_string(),
        ));
    }
    let mut envelope = read_envelope()?;
    envelope.timeout_seconds = timeout_seconds;
    write_envelope(&envelope)?;
    let mut session = state.session.lock().map_err(|_| AppError::StateLock)?;
    session.timeout_seconds = timeout_seconds;
    Ok(timeout_seconds)
}

pub fn security_status(state: &AppState) -> SecurityStatus {
    let storage = crate::storage::status();
    let configured = storage.available && is_configured();
    let (unlocked, secret_authorized, timeout_seconds) = crate::state::session_snapshot(state);
    SecurityStatus {
        storage_available: storage.available,
        storage_root: storage.root,
        configured,
        unlocked,
        secret_authorized,
        timeout_seconds,
        message: storage.message,
    }
}
