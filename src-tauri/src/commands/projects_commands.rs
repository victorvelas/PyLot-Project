use crate::models::project::{ProjectListPage, SortField, SortOrder};
use crate::services::projects_service::{load_projects, query_projects, read_thumbnail_data_url};
use crate::utilities::json_utilities::{projects_file_path, thumbnail_root};

#[tauri::command]
pub fn list_projects(
    app: tauri::AppHandle,
    query: Option<String>,
    page: usize,
    page_size: usize,
    sort: SortField,
    order: SortOrder,
) -> Result<ProjectListPage, String> {
    let path = projects_file_path(&app)?;
    let projects = load_projects(&path)?;
    Ok(query_projects(projects, query, page, page_size, sort, order))
}

#[tauri::command]
pub fn get_project_thumbnail(
    app: tauri::AppHandle,
    thumbnail: String,
) -> Result<Option<String>, String> {
    let root = thumbnail_root(&app)?;
    read_thumbnail_data_url(&root, &thumbnail)
}
