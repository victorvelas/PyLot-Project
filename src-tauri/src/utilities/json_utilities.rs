use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use tauri::Manager;
use uuid::Uuid;

pub const STORAGE_DIR_NAME: &str = "PyLotProjects";
pub const PROJECTS_FILE_NAME: &str = "projects.json";
pub const PROJECTS_DIR: &str = "projects";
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

pub fn projects_root(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    Ok(storage_root(app)?.join(PROJECTS_DIR))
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

pub fn write_text_file_atomic(path: &Path, content: &str) -> Result<(), String> {
    let parent = path.parent().ok_or_else(|| {
        format!(
            "Could not determine parent directory for file '{}'.",
            path.display()
        )
    })?;
    let file_name = path
        .file_name()
        .and_then(|value| value.to_str())
        .ok_or_else(|| format!("Could not determine file name for '{}'.", path.display()))?;

    fs::create_dir_all(parent).map_err(|error| {
        format!(
            "Could not create directory '{}': {error}",
            parent.display()
        )
    })?;

    let temp_path = parent.join(format!(".{file_name}.{}.tmp", Uuid::new_v4()));
    let write_result = (|| -> Result<(), std::io::Error> {
        let mut file = fs::File::create(&temp_path)?;
        file.write_all(content.as_bytes())?;
        file.sync_all()?;
        fs::rename(&temp_path, path)?;
        Ok(())
    })();

    if let Err(error) = write_result {
        let _ = fs::remove_file(&temp_path);
        return Err(format!("Could not write file '{}': {error}", path.display()));
    }

    Ok(())
}
