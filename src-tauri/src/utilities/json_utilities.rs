use std::fs;
use std::path::{Path, PathBuf};
use tauri::Manager;

pub const STORAGE_DIR_NAME: &str = "PyLotProjects";
pub const PROJECTS_FILE_NAME: &str = "projects.json";
pub const THUMBNAIL_DIR: &str = "projects/thumbnail";

pub fn storage_root(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let app_data_dir = app
        .path()
        .app_data_dir()
        .map_err(|error| format!("Could not resolve application data directory: {error}"))?;
    Ok(app_data_dir.join(STORAGE_DIR_NAME))
}

pub fn projects_file_path(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    Ok(storage_root(app)?.join(PROJECTS_FILE_NAME))
}

pub fn thumbnail_root(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    Ok(storage_root(app)?.join(THUMBNAIL_DIR))
}

pub fn read_text_file(path: &Path) -> Result<Option<String>, String> {
    if !path.exists() {
        return Ok(None);
    }

    let content = fs::read_to_string(path).map_err(|error| {
        format!("Could not read file '{}': {error}", path.display())
    })?;

    Ok(Some(content))
}

pub fn read_bytes(path: &Path) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|error| format!("Could not read file '{}': {error}", path.display()))
}
