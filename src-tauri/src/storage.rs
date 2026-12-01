use crate::error::AppError;
use std::fs;
use std::path::{Path, PathBuf};

#[path = "storage/db.rs"]
pub mod db;

pub const STORAGE_ROOT: &str = r"E:\Lexora";

#[derive(Debug, Clone)]
pub struct StoragePaths {
    pub root: PathBuf,
    pub data: PathBuf,
    pub backups: PathBuf,
    pub documents: PathBuf,
    pub logs: PathBuf,
    pub settings: PathBuf,
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageStatus {
    pub available: bool,
    pub root: String,
    pub message: Option<String>,
}

pub fn resolve_paths() -> StoragePaths {
    let root = PathBuf::from(STORAGE_ROOT);
    StoragePaths {
        data: root.join("Data"),
        backups: root.join("Backups"),
        documents: root.join("Documents"),
        logs: root.join("Logs"),
        settings: root.join("Settings"),
        root,
    }
}

pub fn ensure_available() -> Result<StoragePaths, AppError> {
    let paths = resolve_paths();
    if !Path::new(r"E:\").is_dir() {
        return Err(AppError::StorageUnavailable(
            "The E: drive is unavailable. Lexora will not use C: or D: for personal data."
                .to_string(),
        ));
    }

    for directory in [
        &paths.root,
        &paths.data,
        &paths.backups,
        &paths.documents,
        &paths.logs,
        &paths.settings,
    ] {
        fs::create_dir_all(directory).map_err(|err| {
            AppError::StorageUnavailable(format!(
                "Unable to prepare Lexora storage at {}: {err}",
                directory.display()
            ))
        })?;
    }

    Ok(paths)
}

pub fn status() -> StorageStatus {
    let paths = resolve_paths();
    match ensure_available() {
        Ok(_) => StorageStatus {
            available: true,
            root: paths.root.display().to_string(),
            message: None,
        },
        Err(AppError::StorageUnavailable(message)) => StorageStatus {
            available: false,
            root: paths.root.display().to_string(),
            message: Some(message),
        },
        Err(err) => StorageStatus {
            available: false,
            root: paths.root.display().to_string(),
            message: Some(err.to_string()),
        },
    }
}

pub fn atomic_write(path: &Path, contents: &[u8]) -> Result<(), AppError> {
    let parent = path.parent().ok_or_else(|| {
        AppError::StorageUnavailable("Storage file has no parent directory.".to_string())
    })?;
    fs::create_dir_all(parent).map_err(|err| AppError::StorageUnavailable(err.to_string()))?;

    let temporary = path.with_extension("tmp");
    fs::write(&temporary, contents).map_err(|err| {
        AppError::StorageUnavailable(format!("Unable to write secure storage file: {err}"))
    })?;
    fs::rename(&temporary, path).map_err(|err| {
        let _ = fs::remove_file(&temporary);
        AppError::StorageUnavailable(format!("Unable to commit secure storage file: {err}"))
    })
}
