use crate::models::git::{GitAvailability, ProjectGitStatus};
use crate::models::project::{
    CreateProjectInput, DeleteProjectResult, Project, ProjectListPage, SortField, SortOrder,
    UpdateProjectInput,
};
use crate::services::git_service;
use crate::services::projects_service;
use crate::utilities::json_utilities::{projects_file_path, projects_root, thumbnail_root};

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
    let projects = projects_service::load_projects(&path)?;
    Ok(projects_service::query_projects(
        projects, query, page, page_size, sort, order,
    ))
}

#[tauri::command]
pub fn get_project(app: tauri::AppHandle, project_id: String) -> Result<Project, String> {
    let path = projects_file_path(&app)?;
    projects_service::get_project(&path, &project_id)
}

#[tauri::command]
pub fn create_project(
    app: tauri::AppHandle,
    input: CreateProjectInput,
) -> Result<Project, String> {
    let projects_file = projects_file_path(&app)?;
    let root = projects_root(&app)?;
    let thumbnails = thumbnail_root(&app)?;
    projects_service::create_project(&projects_file, &root, &thumbnails, input)
}

#[tauri::command]
pub fn update_project(
    app: tauri::AppHandle,
    project_id: String,
    input: UpdateProjectInput,
) -> Result<Project, String> {
    let projects_file = projects_file_path(&app)?;
    let root = projects_root(&app)?;
    let thumbnails = thumbnail_root(&app)?;
    projects_service::update_project(&projects_file, &root, &thumbnails, &project_id, input)
}

#[tauri::command]
pub fn delete_project(
    app: tauri::AppHandle,
    project_id: String,
) -> Result<DeleteProjectResult, String> {
    let projects_file = projects_file_path(&app)?;
    let root = projects_root(&app)?;
    projects_service::delete_project(&projects_file, &root, &project_id)
}

#[tauri::command]
pub fn get_project_thumbnail(
    app: tauri::AppHandle,
    thumbnail: String,
) -> Result<Option<String>, String> {
    let root = thumbnail_root(&app)?;
    projects_service::read_thumbnail_data_url(&root, &thumbnail)
}

#[tauri::command]
pub fn import_project_thumbnail(
    app: tauri::AppHandle,
    source_path: String,
) -> Result<String, String> {
    let root = thumbnail_root(&app)?;
    projects_service::import_project_thumbnail(&root, &source_path)
}

#[tauri::command]
pub fn preview_project_thumbnail(source_path: String) -> Result<String, String> {
    projects_service::preview_thumbnail_data_url(&source_path)
}

#[tauri::command]
pub fn check_git_available() -> Result<GitAvailability, String> {
    git_service::check_git_available()
}

#[tauri::command]
pub fn get_project_git_status(
    app: tauri::AppHandle,
    project_id: String,
) -> Result<ProjectGitStatus, String> {
    let projects_file = projects_file_path(&app)?;
    let root = projects_root(&app)?;
    projects_service::get_project_git_status(&projects_file, &root, &project_id)
}

#[tauri::command]
pub fn remove_project_git(
    app: tauri::AppHandle,
    project_id: String,
) -> Result<Project, String> {
    let projects_file = projects_file_path(&app)?;
    let root = projects_root(&app)?;
    projects_service::remove_project_git(&projects_file, &root, &project_id)
}

#[tauri::command]
pub fn open_project_folder(
    app: tauri::AppHandle,
    project_id: String,
) -> Result<(), String> {
    let projects_file = projects_file_path(&app)?;
    let root = projects_root(&app)?;
    projects_service::open_project_folder(&projects_file, &root, &project_id)
}
