use serde::Serialize;
use thiserror::Error;

/// Unified backend error type serialized safely across Tauri IPC.
#[derive(Debug, Error)]
pub enum AppError {
    #[error("Window '{0}' is unavailable")]
    WindowNotFound(String),

    #[error("Failed to position or update window: {0}")]
    WindowOperation(String),

    #[error("Internal state lock error")]
    StateLock,

    #[error("{0}")]
    Validation(String),

    #[error("Windows Credential Manager error: {0}")]
    Keyring(String),

    #[error("No Gemini API key is configured. Open Settings to add your free Google AI Studio API key.")]
    ApiKeyMissing,

    #[error("Your Gemini API key was rejected (HTTP {0}). Verify it in Settings or generate a new key in Google AI Studio.")]
    GeminiAuth(u16),

    #[error("Gemini free-tier rate limit or quota exceeded (HTTP 429). Please wait a moment and try again.")]
    GeminiRateLimited,

    #[error("The selected Gemini model is unavailable or unsupported (HTTP {0}). Choose another verified free-tier model in Settings.")]
    GeminiModelUnavailable(u16),

    #[error("Gemini service is temporarily unavailable (HTTP 503). Please try again shortly.")]
    GeminiUnavailable,

    #[error("Gemini rejected the request (HTTP {0}): {1}")]
    GeminiBadRequest(u16, String),

    #[error("Request to Gemini timed out. Check your internet connection and try again.")]
    GeminiTimeout,

    #[error("Unable to reach Gemini API: {0}")]
    GeminiNetwork(String),

    #[error("Received an incomplete or invalid response from Gemini: {0}")]
    GeminiInvalidResponse(String),

    #[error("Failed to write to clipboard: {0}")]
    Clipboard(String),

    #[error("Lexora storage is unavailable: {0}")]
    StorageUnavailable(String),

    #[error("Authentication failed. Protected information remains locked.")]
    AuthenticationFailed,

    #[error("Authentication metadata error: {0}")]
    Authentication(String),

    #[error("Cryptographic operation failed: {0}")]
    Crypto(String),

    #[error("Lexora is locked. Authenticate before accessing protected information.")]
    Locked,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SerializedError {
    pub code: &'static str,
    pub message: String,
}

impl serde::Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let code = match self {
            AppError::WindowNotFound(_) => "WINDOW_NOT_FOUND",
            AppError::WindowOperation(_) => "WINDOW_OPERATION_FAILED",
            AppError::StateLock => "STATE_LOCK_ERROR",
            AppError::Validation(_) => "VALIDATION_ERROR",
            AppError::Keyring(_) => "KEYRING_ERROR",
            AppError::ApiKeyMissing => "API_KEY_MISSING",
            AppError::GeminiAuth(_) => "GEMINI_AUTH_ERROR",
            AppError::GeminiRateLimited => "GEMINI_RATE_LIMITED",
            AppError::GeminiModelUnavailable(_) => "GEMINI_MODEL_UNAVAILABLE",
            AppError::GeminiUnavailable => "GEMINI_SERVICE_UNAVAILABLE",
            AppError::GeminiBadRequest(_, _) => "GEMINI_BAD_REQUEST",
            AppError::GeminiTimeout => "GEMINI_TIMEOUT",
            AppError::GeminiNetwork(_) => "GEMINI_NETWORK_ERROR",
            AppError::GeminiInvalidResponse(_) => "GEMINI_INVALID_RESPONSE",
            AppError::Clipboard(_) => "CLIPBOARD_ERROR",
            AppError::StorageUnavailable(_) => "STORAGE_UNAVAILABLE",
            AppError::AuthenticationFailed => "AUTHENTICATION_FAILED",
            AppError::Authentication(_) => "AUTHENTICATION_ERROR",
            AppError::Crypto(_) => "CRYPTO_ERROR",
            AppError::Locked => "LOCKED",
        };
        SerializedError {
            code,
            message: self.to_string(),
        }
        .serialize(serializer)
    }
}
