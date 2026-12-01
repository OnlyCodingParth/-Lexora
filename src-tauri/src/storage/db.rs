use crate::crypto::encrypt;
use crate::error::AppError;
use crate::storage::{atomic_write, ensure_available};
use rusqlite::Connection;
use std::fs;

const DATABASE_FILE: &str = "vault.sqlite.enc";
const FOUNDATION_MARKER: &[u8] = b"Lexora encrypted SQLite foundation v1";

pub fn open_foundation_connection() -> Result<Connection, AppError> {
    let connection = Connection::open_in_memory()
        .map_err(|err| AppError::Crypto(format!("Unable to initialize SQLite: {err}")))?;
    connection
        .execute_batch(
            "PRAGMA foreign_keys = ON;
             CREATE TABLE IF NOT EXISTS schema_metadata (
               key TEXT PRIMARY KEY NOT NULL,
               value TEXT NOT NULL
             );
             INSERT OR IGNORE INTO schema_metadata(key, value)
               VALUES ('schema_version', '1');",
        )
        .map_err(|err| AppError::Crypto(format!("Unable to apply SQLite foundation schema: {err}")))?;
    Ok(connection)
}

pub fn initialize_foundation(vault_key: &[u8; 32]) -> Result<(), AppError> {
    let paths = ensure_available()?;
    let _ = open_foundation_connection()?;
    let path = paths.data.join(DATABASE_FILE);
    if path.exists() {
        let bytes = fs::read(&path)
            .map_err(|err| AppError::Crypto(format!("Unable to read encrypted database marker: {err}")))?;
        if bytes.is_empty() {
            return Err(AppError::Crypto(
                "Encrypted database marker is empty or corrupted.".to_string(),
            ));
        }
        return Ok(());
    }

    let envelope = encrypt(vault_key, FOUNDATION_MARKER)?;
    let encoded = serde_json::to_vec(&envelope)
        .map_err(|err| AppError::Crypto(format!("Unable to serialize database marker: {err}")))?;
    atomic_write(&path, &encoded)
}
