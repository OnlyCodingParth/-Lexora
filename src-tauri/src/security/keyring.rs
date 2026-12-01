use crate::error::AppError;
use keyring::{Entry, Error as KeyringError};
use serde::Serialize;

const KEYRING_SERVICE: &str = "Lexora";
const KEYRING_ACCOUNT: &str = "gemini_api_key";

/// Public, non-secret status returned to the frontend. Never includes the raw API key.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ApiKeyStatus {
    pub configured: bool,
    pub masked_preview: Option<String>,
}

fn open_entry() -> Result<Entry, AppError> {
    Entry::new(KEYRING_SERVICE, KEYRING_ACCOUNT)
        .map_err(|err| AppError::Keyring(err.to_string()))
}

/// Formats a masked preview without exposing the secret key.
pub fn mask_api_key(raw: &str) -> String {
    let trimmed = raw.trim();
    let char_count = trimmed.chars().count();
    if char_count <= 10 {
        return "••••••••".to_string();
    }
    let prefix: String = trimmed.chars().take(4).collect();
    let suffix: String = trimmed
        .chars()
        .rev()
        .take(4)
        .collect::<String>()
        .chars()
        .rev()
        .collect();
    format!("{prefix}••••{suffix}")
}

/// Validates user-submitted API key syntax before writing to Windows Credential Manager.
pub fn validate_api_key_input(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation(
            "Please enter a Gemini API key before saving.".to_string(),
        ));
    }
    if trimmed.chars().any(char::is_whitespace) {
        return Err(AppError::Validation(
            "The API key must not contain spaces or line breaks.".to_string(),
        ));
    }
    if trimmed.chars().count() < 16 {
        return Err(AppError::Validation(
            "The API key appears too short. Paste the full key from Google AI Studio.".to_string(),
        ));
    }
    Ok(trimmed.to_string())
}

pub fn save_api_key(raw_key: &str) -> Result<ApiKeyStatus, AppError> {
    let key = validate_api_key_input(raw_key)?;
    let entry = open_entry()?;
    entry
        .set_password(&key)
        .map_err(|err| AppError::Keyring(err.to_string()))?;

    Ok(ApiKeyStatus {
        configured: true,
        masked_preview: Some(mask_api_key(&key)),
    })
}

pub fn get_api_key_status() -> Result<ApiKeyStatus, AppError> {
    let entry = open_entry()?;
    match entry.get_password() {
        Ok(secret) => {
            let trimmed = secret.trim();
            if trimmed.is_empty() {
                Ok(ApiKeyStatus {
                    configured: false,
                    masked_preview: None,
                })
            } else {
                Ok(ApiKeyStatus {
                    configured: true,
                    masked_preview: Some(mask_api_key(trimmed)),
                })
            }
        }
        Err(KeyringError::NoEntry) => Ok(ApiKeyStatus {
            configured: false,
            masked_preview: None,
        }),
        Err(err) => Err(AppError::Keyring(err.to_string())),
    }
}

pub fn delete_api_key() -> Result<ApiKeyStatus, AppError> {
    let entry = open_entry()?;
    match entry.delete_credential() {
        Ok(()) | Err(KeyringError::NoEntry) => Ok(ApiKeyStatus {
            configured: false,
            masked_preview: None,
        }),
        Err(err) => Err(AppError::Keyring(err.to_string())),
    }
}

/// Reads the raw Gemini API key strictly within the Rust backend.
pub(crate) fn read_api_key() -> Result<String, AppError> {
    let entry = open_entry()?;
    match entry.get_password() {
        Ok(secret) => {
            let trimmed = secret.trim().to_string();
            if trimmed.is_empty() {
                Err(AppError::ApiKeyMissing)
            } else {
                Ok(trimmed)
            }
        }
        Err(KeyringError::NoEntry) => Err(AppError::ApiKeyMissing),
        Err(err) => Err(AppError::Keyring(err.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masks_key_without_revealing_middle() {
        assert_eq!(mask_api_key("AIzaSyDummyExampleKey123456"), "AIza••••3456");
        assert_eq!(mask_api_key("short"), "••••••••");
    }

    #[test]
    fn validates_api_key_input() {
        assert!(validate_api_key_input("   ").is_err());
        assert!(validate_api_key_input("AIza key with space").is_err());
        assert!(validate_api_key_input("too_short").is_err());
        assert_eq!(
            validate_api_key_input("  AIzaSyExampleValidKey123456  ").unwrap(),
            "AIzaSyExampleValidKey123456"
        );
    }
}
