use base64::Engine;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::Mutex;
use uuid::Uuid;

use crate::models::git::ProjectGitStatus;
use crate::models::project::{
    CreateProjectInput, DeleteProjectResult, Project, ProjectListPage, ProjectType,
    ProjectsDocument, SortField, SortOrder, UpdateProjectInput, MAX_DESCRIPTION_LENGTH,
    MAX_THUMBNAIL_SIZE_BYTES, PROJECTS_DOCUMENT_VERSION, README_FILE_NAME,
    SUPPORTED_DOCUMENT_VERSIONS,
};
use crate::services::git_service;
use crate::utilities::json_utilities::{read_bytes, read_text_file, write_text_file_atomic};
use crate::utilities::pagination_utilities::paginate;
use crate::utilities::time_utilities::current_timestamp_utc;

const RESERVED_PROJECT_ALIAS: &str = "thumbnail";
const DELETE_FOLDER_WARNING: &str = "The project was removed, but the directory is stuck, make sure there is no any application using that project and try to remove it by yourself";

static WRITE_LOCK: Mutex<()> = Mutex::new(());

pub fn load_projects(path: &Path) -> Result<Vec<Project>, String> {
    let Some(content) = read_text_file(path)? else {
        return Ok(Vec::new());
    };

    let mut document: ProjectsDocument = serde_json::from_str(&content).map_err(|error| {
        format!(
            "Projects file '{}' contains invalid JSON: {error}",
            path.display()
        )
    })?;

    if !SUPPORTED_DOCUMENT_VERSIONS.contains(&document.version) {
        return Err(format!(
            "Unsupported projects file version {}. Expected versions 1 or 2.",
            document.version
        ));
    }

    for project in &mut document.projects {
        normalize_loaded_project(project);
    }

    Ok(document.projects)
}

fn normalize_loaded_project(project: &mut Project) {
    if project.alias.trim().is_empty() {
        project.alias = derive_alias(&project.name);
    }
}

fn derive_alias(name: &str) -> String {
    let mut alias = String::new();
    let mut last_was_hyphen = false;

    for character in name.chars() {
        if character.is_ascii_alphanumeric() {
            alias.push(character.to_ascii_lowercase());
            last_was_hyphen = false;
        } else if !last_was_hyphen && !alias.is_empty() {
            alias.push('-');
            last_was_hyphen = true;
        }
    }

    while alias.ends_with('-') {
        alias.pop();
    }

    if alias.is_empty() {
        "project".to_string()
    } else {
        alias
    }
}

fn save_projects(path: &Path, projects: &[Project]) -> Result<(), String> {
    let document = ProjectsDocument {
        version: PROJECTS_DOCUMENT_VERSION,
        projects: projects.to_vec(),
    };
    let content = serde_json::to_string_pretty(&document)
        .map_err(|error| format!("Could not serialize projects file: {error}"))?;
    write_text_file_atomic(path, &content)
}

fn acquire_write_lock() -> Result<std::sync::MutexGuard<'static, ()>, String> {
    WRITE_LOCK
        .lock()
        .map_err(|_| "Projects storage is currently unavailable.".to_string())
}

pub fn get_project(projects_file: &Path, project_id: &str) -> Result<Project, String> {
    let projects = load_projects(projects_file)?;
    let index = find_project_index(&projects, project_id)?;
    Ok(projects[index].clone())
}

fn find_project_index(projects: &[Project], project_id: &str) -> Result<usize, String> {
    let target = project_id.trim();
    if target.is_empty() {
        return Err("Project identifier is required.".to_string());
    }

    projects
        .iter()
        .position(|project| project.id == target)
        .ok_or_else(|| format!("Project '{target}' was not found."))
}

struct CommonFields {
    name: String,
    alias: String,
    description: String,
    use_git: bool,
    git_repository_url: Option<String>,
    git_push_on_save: bool,
}

fn normalize_common_fields(
    name: &str,
    alias: &str,
    description: &str,
    use_git: bool,
    git_repository_url: Option<String>,
    git_push_on_save: bool,
) -> Result<CommonFields, String> {
    let name = name.trim().to_string();
    if name.is_empty() {
        return Err("name: Project name is required.".to_string());
    }

    let alias = alias.trim().to_string();
    if alias.is_empty() {
        return Err("alias: Project alias is required.".to_string());
    }
    if !is_valid_alias(&alias) {
        return Err(
            "alias: Project alias must use kebab-case (lowercase letters, numbers, and hyphens)."
                .to_string(),
        );
    }
    if alias == RESERVED_PROJECT_ALIAS {
        return Err("alias: Project alias 'thumbnail' is reserved.".to_string());
    }

    if description.chars().count() > MAX_DESCRIPTION_LENGTH {
        return Err(format!(
            "description: Description must be {MAX_DESCRIPTION_LENGTH} characters or fewer."
        ));
    }

    let git_repository_url = git_repository_url
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty());
    if use_git && git_repository_url.is_none() {
        return Err(
            "git_repository_url: Git repository URL is required when Use git is enabled."
                .to_string(),
        );
    }

    let (git_repository_url, git_push_on_save) = if use_git {
        (git_repository_url, git_push_on_save)
    } else {
        (None, false)
    };

    Ok(CommonFields {
        name,
        alias,
        description: description.to_string(),
        use_git,
        git_repository_url,
        git_push_on_save,
    })
}

fn is_valid_alias(alias: &str) -> bool {
    if alias.is_empty()
        || alias.starts_with('-')
        || alias.ends_with('-')
        || alias.contains("--")
    {
        return false;
    }

    alias
        .chars()
        .all(|character| character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-')
}

fn ensure_unique(
    projects: &[Project],
    name: &str,
    alias: &str,
    exclude_id: Option<&str>,
) -> Result<(), String> {
    for project in projects {
        if exclude_id == Some(project.id.as_str()) {
            continue;
        }
        if project.name.trim() == name {
            return Err("name: A project with this name already exists.".to_string());
        }
    }

    for project in projects {
        if exclude_id == Some(project.id.as_str()) {
            continue;
        }
        if project.alias.trim() == alias {
            return Err("alias: A project with this alias already exists.".to_string());
        }
    }

    Ok(())
}

struct ThumbnailSource {
    path: PathBuf,
    extension: String,
}

fn prepare_thumbnail_source(source_path: Option<String>) -> Result<Option<ThumbnailSource>, String> {
    let Some(source_path) = source_path
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
    else {
        return Ok(None);
    };

    validate_thumbnail_source(Path::new(&source_path)).map(Some)
}

fn validate_thumbnail_source(source: &Path) -> Result<ThumbnailSource, String> {
    if source.as_os_str().is_empty() {
        return Err("thumbnail: Thumbnail path cannot be empty.".to_string());
    }

    let metadata = fs::metadata(source).map_err(|error| {
        format!("thumbnail: Could not read the selected thumbnail: {error}")
    })?;
    if !metadata.is_file() {
        return Err("thumbnail: The selected thumbnail must be a file.".to_string());
    }
    if metadata.len() > MAX_THUMBNAIL_SIZE_BYTES {
        return Err("thumbnail: Thumbnail exceeds the maximum allowed size of 100 MB.".to_string());
    }

    let extension = source
        .extension()
        .and_then(|value| value.to_str())
        .map(|value| value.to_ascii_lowercase())
        .filter(|value| matches!(value.as_str(), "png" | "jpg" | "jpeg" | "gif"))
        .ok_or_else(|| {
            "thumbnail: Thumbnail file type is not allowed. Allowed types: png, jpg, jpeg, gif."
                .to_string()
        })?;

    Ok(ThumbnailSource {
        path: source.to_path_buf(),
        extension,
    })
}

fn store_thumbnail(thumbnail_root: &Path, source: &ThumbnailSource) -> Result<String, String> {
    fs::create_dir_all(thumbnail_root).map_err(|error| {
        format!(
            "Could not create thumbnail directory '{}': {error}",
            thumbnail_root.display()
        )
    })?;

    let file_name = format!("{}.{}", Uuid::new_v4(), source.extension);
    let destination = thumbnail_root.join(&file_name);
    fs::copy(&source.path, &destination)
        .map_err(|error| format!("Could not import the selected thumbnail: {error}"))?;

    Ok(file_name)
}

pub fn import_project_thumbnail(thumbnail_root: &Path, source_path: &str) -> Result<String, String> {
    let Some(source) = prepare_thumbnail_source(Some(source_path.to_string()))? else {
        return Err("thumbnail: Thumbnail path cannot be empty.".to_string());
    };

    store_thumbnail(thumbnail_root, &source)
}

pub fn create_project(
    projects_file: &Path,
    projects_root: &Path,
    thumbnail_root: &Path,
    input: CreateProjectInput,
) -> Result<Project, String> {
    let fields = normalize_common_fields(
        &input.name,
        &input.alias,
        &input.description,
        input.use_git,
        input.git_repository_url,
        input.git_push_on_save,
    )?;
    let thumbnail_source = prepare_thumbnail_source(input.thumbnail_source_path)?;

    if fields.use_git {
        git_service::ensure_git_available()?;
    }

    let _guard = acquire_write_lock()?;
    let mut projects = load_projects(projects_file)?;
    ensure_unique(&projects, &fields.name, &fields.alias, None)?;

    let project_dir = projects_root.join(&fields.alias);
    if project_dir.exists() {
        return Err(format!(
            "alias: A project folder for alias '{}' already exists.",
            fields.alias
        ));
    }

    let imported_thumbnail = match &thumbnail_source {
        Some(source) => Some(store_thumbnail(thumbnail_root, source)?),
        None => None,
    };

    if let Err(error) = fs::create_dir_all(projects_root) {
        let cleanup = cleanup_thumbnail_only(thumbnail_root, imported_thumbnail.as_deref());
        let message = format!(
            "Could not create projects directory '{}': {error}",
            projects_root.display()
        );
        return Err(format_error_with_cleanup(message, cleanup));
    }

    if let Err(error) = fs::create_dir(&project_dir) {
        let cleanup = cleanup_thumbnail_only(thumbnail_root, imported_thumbnail.as_deref());
        let message = if error.kind() == std::io::ErrorKind::AlreadyExists {
            format!(
                "alias: A project folder for alias '{}' already exists.",
                fields.alias
            )
        } else {
            format!("Could not create the project folder: {error}")
        };
        return Err(format_error_with_cleanup(message, cleanup));
    }

    if let Err(error) = write_readme_if_missing(&project_dir, input.project_type, &fields.name) {
        let cleanup = cleanup_failed_create(&project_dir, thumbnail_root, imported_thumbnail.as_deref());
        return Err(format_error_with_cleanup(error, cleanup));
    }

    let timestamp = current_timestamp_utc();
    let project = Project {
        id: Uuid::new_v4().to_string(),
        name: fields.name,
        alias: fields.alias,
        description: fields.description,
        thumbnail: imported_thumbnail,
        project_type: input.project_type,
        project_dir: Some(project_dir.to_string_lossy().to_string()),
        use_git: fields.use_git,
        git_repository_url: fields.git_repository_url,
        git_push_on_save: fields.git_push_on_save,
        created_at: timestamp.clone(),
        updated_at: timestamp,
    };

    projects.push(project.clone());
    if let Err(error) = save_projects(projects_file, &projects) {
        let cleanup = cleanup_failed_create(&project_dir, thumbnail_root, project.thumbnail.as_deref());
        return Err(format_error_with_cleanup(error, cleanup));
    }

    if project.use_git {
        bootstrap_git(
            &project_dir,
            project.git_repository_url.as_deref().unwrap_or_default(),
            project.git_push_on_save,
            project.project_type,
            &project.name,
        )?;
    }

    Ok(project)
}

fn bootstrap_git(
    project_dir: &Path,
    repository_url: &str,
    push_on_save: bool,
    project_type: ProjectType,
    project_name: &str,
) -> Result<(), String> {
    let readme = readme_content(project_type, project_name);
    git_service::bootstrap_project_git(project_dir, repository_url, push_on_save, &readme)
}

pub fn update_project(
    projects_file: &Path,
    projects_root: &Path,
    thumbnail_root: &Path,
    project_id: &str,
    input: UpdateProjectInput,
) -> Result<Project, String> {
    let fields = normalize_common_fields(
        &input.name,
        &input.alias,
        &input.description,
        input.use_git,
        input.git_repository_url,
        input.git_push_on_save,
    )?;
    let thumbnail_source = prepare_thumbnail_source(input.thumbnail_source_path)?;

    let _guard = acquire_write_lock()?;
    let mut projects = load_projects(projects_file)?;
    let index = find_project_index(&projects, project_id)?;
    let existing = projects[index].clone();
    ensure_unique(&projects, &fields.name, &fields.alias, Some(existing.id.as_str()))?;

    let git_bootstrap_dir = if fields.use_git {
        git_service::ensure_git_available()?;
        let project_dir = existing.project_dir.as_deref().ok_or_else(|| {
            "git initialization failed: Project folder is not available.".to_string()
        })?;
        let managed_dir = resolve_managed_project_dir(projects_root, project_dir)
            .map_err(|error| format!("git initialization failed: {error}"))?;
        if git_service::has_git_metadata(&managed_dir) {
            None
        } else {
            Some(managed_dir)
        }
    } else {
        None
    };

    let previous_thumbnail = existing.thumbnail.clone();
    let imported_thumbnail = match &thumbnail_source {
        Some(source) => Some(store_thumbnail(thumbnail_root, source)?),
        None => None,
    };
    let thumbnail = match &imported_thumbnail {
        Some(value) => Some(value.clone()),
        None => previous_thumbnail.clone(),
    };

    let updated = Project {
        id: existing.id.clone(),
        name: fields.name,
        alias: fields.alias,
        description: fields.description,
        thumbnail,
        project_type: existing.project_type,
        project_dir: existing.project_dir.clone(),
        use_git: fields.use_git,
        git_repository_url: fields.git_repository_url,
        git_push_on_save: fields.git_push_on_save,
        created_at: existing.created_at,
        updated_at: current_timestamp_utc(),
    };

    projects[index] = updated.clone();
    if let Err(error) = save_projects(projects_file, &projects) {
        let cleanup = cleanup_thumbnail_only(thumbnail_root, imported_thumbnail.as_deref());
        return Err(format_error_with_cleanup(error, cleanup));
    }

    if let Some(new_thumbnail) = imported_thumbnail {
        if let Some(previous_thumbnail) = previous_thumbnail {
            if previous_thumbnail != new_thumbnail {
                if let Err(error) = remove_managed_thumbnail(thumbnail_root, &previous_thumbnail) {
                    return Err(format!(
                        "Project was updated, but the previous thumbnail could not be removed: {error}"
                    ));
                }
            }
        }
    }

    if let Some(project_dir) = git_bootstrap_dir {
        bootstrap_git(
            &project_dir,
            updated.git_repository_url.as_deref().unwrap_or_default(),
            updated.git_push_on_save,
            updated.project_type,
            &updated.name,
        )?;
    }

    Ok(updated)
}

pub fn open_project_folder(
    projects_file: &Path,
    projects_root: &Path,
    project_id: &str,
) -> Result<(), String> {
    let projects = load_projects(projects_file)?;
    let index = find_project_index(&projects, project_id)?;
    let project_dir = projects[index]
        .project_dir
        .as_deref()
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| "Project folder is not available.".to_string())?;
    let managed_dir = resolve_managed_project_dir(projects_root, project_dir)?;

    tauri_plugin_opener::open_path(&managed_dir, None::<&str>)
        .map_err(|error| format!("Could not open the project folder in the file explorer: {error}"))
}

pub fn get_project_git_status(
    projects_file: &Path,
    projects_root: &Path,
    project_id: &str,
) -> Result<ProjectGitStatus, String> {
    let projects = load_projects(projects_file)?;
    let index = find_project_index(&projects, project_id)?;
    let Some(project_dir) = projects[index].project_dir.as_deref() else {
        return Ok(ProjectGitStatus {
            git_initialized: false,
        });
    };

    if !Path::new(project_dir).exists() {
        return Ok(ProjectGitStatus {
            git_initialized: false,
        });
    }

    let managed_dir = resolve_managed_project_dir(projects_root, project_dir)?;
    Ok(ProjectGitStatus {
        git_initialized: git_service::has_git_metadata(&managed_dir),
    })
}

pub fn remove_project_git(
    projects_file: &Path,
    projects_root: &Path,
    project_id: &str,
) -> Result<Project, String> {
    let _guard = acquire_write_lock()?;
    let mut projects = load_projects(projects_file)?;
    let index = find_project_index(&projects, project_id)?;
    let existing = projects[index].clone();

    let git_removal_dir = match existing.project_dir.as_deref() {
        Some(project_dir) if Path::new(project_dir).exists() => {
            let managed_dir = resolve_managed_project_dir(projects_root, project_dir)?;
            if git_service::resolve_git_metadata_path(&managed_dir)?.is_some() {
                Some(managed_dir)
            } else {
                None
            }
        }
        _ => None,
    };

    let updated = Project {
        use_git: false,
        git_repository_url: None,
        git_push_on_save: false,
        updated_at: current_timestamp_utc(),
        ..existing.clone()
    };

    projects[index] = updated.clone();
    save_projects(projects_file, &projects)?;

    if let Some(project_dir) = git_removal_dir {
        if let Err(error) = git_service::remove_project_git_dir(&project_dir) {
            projects[index] = existing;
            if let Err(restore_error) = save_projects(projects_file, &projects) {
                return Err(format!(
                    "{error} The project record could not be restored: {restore_error}"
                ));
            }
            return Err(error);
        }
    }

    Ok(updated)
}

pub fn delete_project(
    projects_file: &Path,
    projects_root: &Path,
    project_id: &str,
) -> Result<DeleteProjectResult, String> {
    let _guard = acquire_write_lock()?;
    let mut projects = load_projects(projects_file)?;
    let index = find_project_index(&projects, project_id)?;
    let removed = projects.remove(index);

    save_projects(projects_file, &projects)?;

    let folder_result = match removed.project_dir.as_deref() {
        Some(project_dir) => delete_managed_project_folder(projects_root, project_dir),
        None => Ok(false),
    };

    match folder_result {
        Ok(deleted_folder) => Ok(DeleteProjectResult {
            deleted_record: true,
            deleted_folder,
            warning: None,
        }),
        Err(_) => Ok(DeleteProjectResult {
            deleted_record: true,
            deleted_folder: false,
            warning: Some(DELETE_FOLDER_WARNING.to_string()),
        }),
    }
}

fn delete_managed_project_folder(projects_root: &Path, project_dir: &str) -> Result<bool, String> {
    let path = Path::new(project_dir);
    if !path.exists() {
        return Ok(false);
    }

    let canonical_target = resolve_managed_project_dir(projects_root, project_dir)?;

    fs::remove_dir_all(&canonical_target)
        .map_err(|error| format!("Could not remove project folder: {error}"))?;

    Ok(true)
}

fn resolve_managed_project_dir(projects_root: &Path, project_dir: &str) -> Result<PathBuf, String> {
    let path = Path::new(project_dir);
    if !path.exists() {
        return Err("Project folder does not exist.".to_string());
    }
    if !projects_root.exists() {
        return Err("Managed projects directory does not exist.".to_string());
    }

    let metadata = fs::symlink_metadata(path)
        .map_err(|error| format!("Could not inspect project folder: {error}"))?;
    if metadata.file_type().is_symlink() {
        return Err("Project folder is a symbolic link.".to_string());
    }

    let canonical_root = fs::canonicalize(projects_root)
        .map_err(|error| format!("Could not resolve managed projects directory: {error}"))?;
    let canonical_target = fs::canonicalize(path)
        .map_err(|error| format!("Could not resolve project folder: {error}"))?;

    if canonical_target == canonical_root {
        return Err("Project folder is the managed projects directory itself.".to_string());
    }
    if canonical_target.parent() != Some(canonical_root.as_path()) {
        return Err("Project folder is outside the managed projects directory.".to_string());
    }
    if canonical_target
        .file_name()
        .and_then(|value| value.to_str())
        == Some(RESERVED_PROJECT_ALIAS)
    {
        return Err("Project folder points to the managed thumbnail directory.".to_string());
    }
    if !canonical_target.is_dir() {
        return Err("Project path is not a directory.".to_string());
    }

    Ok(canonical_target)
}

fn cleanup_thumbnail_only(thumbnail_root: &Path, thumbnail: Option<&str>) -> Option<String> {
    let thumbnail = thumbnail?;
    remove_managed_thumbnail(thumbnail_root, thumbnail)
        .err()
        .map(|error| format!("could not remove imported thumbnail: {error}"))
}

fn cleanup_failed_create(
    project_dir: &Path,
    thumbnail_root: &Path,
    thumbnail: Option<&str>,
) -> Option<String> {
    let mut notes = Vec::new();

    if project_dir.exists() {
        if let Err(error) = fs::remove_dir_all(project_dir) {
            notes.push(format!(
                "could not remove project folder created during the failed operation: {error}"
            ));
        }
    }

    if let Some(error) = cleanup_thumbnail_only(thumbnail_root, thumbnail) {
        notes.push(error);
    }

    if notes.is_empty() {
        None
    } else {
        Some(notes.join("; "))
    }
}

fn format_error_with_cleanup(message: String, cleanup: Option<String>) -> String {
    match cleanup {
        Some(details) => format!("{message} Cleanup also failed: {details}"),
        None => message,
    }
}

fn remove_managed_thumbnail(thumbnail_root: &Path, thumbnail: &str) -> Result<(), String> {
    let Ok(relative) = validate_thumbnail_path(thumbnail) else {
        return Ok(());
    };

    if !thumbnail_root.exists() {
        return Ok(());
    }

    let canonical_root = fs::canonicalize(thumbnail_root)
        .map_err(|error| format!("Could not resolve thumbnail directory: {error}"))?;
    let candidate = thumbnail_root.join(&relative);
    if !candidate.exists() {
        return Ok(());
    }

    let canonical_candidate = fs::canonicalize(&candidate)
        .map_err(|error| format!("Could not resolve thumbnail file: {error}"))?;
    if !canonical_candidate.starts_with(&canonical_root) || canonical_candidate == canonical_root {
        return Ok(());
    }
    if !canonical_candidate.is_file() {
        return Ok(());
    }

    fs::remove_file(&canonical_candidate)
        .map_err(|error| format!("Could not remove thumbnail file: {error}"))
}

pub fn write_readme_if_missing(
    project_dir: &Path,
    project_type: ProjectType,
    project_name: &str,
) -> Result<bool, String> {
    let readme_path = project_dir.join(README_FILE_NAME);
    if readme_path.exists() {
        return Ok(false);
    }

    let content = readme_content(project_type, project_name);
    fs::write(&readme_path, content).map_err(|error| {
        format!("Could not create '{README_FILE_NAME}' in the project folder: {error}")
    })?;

    Ok(true)
}

pub fn readme_content(project_type: ProjectType, project_name: &str) -> String {
    let title = project_name.trim();
    let intro = match project_type {
        ProjectType::WebDjango => "A Django web application managed with PyLot.",
        ProjectType::WebFlask => "A Flask web application managed with PyLot.",
        ProjectType::WebFastapi => "A FastAPI web API managed with PyLot.",
        ProjectType::DataScience => "A data science and notebooks project managed with PyLot.",
        ProjectType::MlTensorflow => "A machine learning project built with TensorFlow and managed with PyLot.",
        ProjectType::MlPytorch => "A machine learning project built with PyTorch and managed with PyLot.",
        ProjectType::AutomationScript => "An automation script project managed with PyLot.",
        ProjectType::PackageLibrary => "A Python package or library project managed with PyLot.",
        ProjectType::Other => "A Python project managed with PyLot.",
    };

    format!("# {title}\n\n{intro}\n")
}

pub fn query_projects(
    mut projects: Vec<Project>,
    query: Option<String>,
    page: usize,
    page_size: usize,
    sort: SortField,
    order: SortOrder,
) -> ProjectListPage {
    let normalized_query = query.unwrap_or_default().trim().to_lowercase();
    projects.retain(|project| matches_query(project, &normalized_query));
    sort_projects(&mut projects, sort, order);
    let (items, total, current_page, page_size) = paginate(projects, page, page_size);

    ProjectListPage {
        items,
        total,
        page: current_page,
        page_size,
    }
}

fn matches_query(project: &Project, query: &str) -> bool {
    if query.is_empty() {
        return true;
    }

    project.name.to_lowercase().contains(query)
}

fn sort_projects(projects: &mut [Project], sort: SortField, order: SortOrder) {
    projects.sort_by(|left, right| {
        let ordering = match sort {
            SortField::Newest => left.created_at.cmp(&right.created_at),
            SortField::RecentlyUpdated => left.updated_at.cmp(&right.updated_at),
            SortField::Name => left.name.to_lowercase().cmp(&right.name.to_lowercase()),
        };

        let ordering = match order {
            SortOrder::Asc => ordering,
            SortOrder::Desc => ordering.reverse(),
        };

        // Deterministic tie-breaker: newest first by created_at, then id.
        if ordering == std::cmp::Ordering::Equal {
            let tie = right.created_at.cmp(&left.created_at);
            if tie == std::cmp::Ordering::Equal {
                return left.id.cmp(&right.id);
            }
            return tie;
        }

        ordering
    });
}

pub fn read_thumbnail_data_url(
    thumbnail_root: &Path,
    thumbnail: &str,
) -> Result<Option<String>, String> {
    let Some(path) = resolve_thumbnail_path(thumbnail_root, thumbnail)? else {
        return Ok(None);
    };

    let mime = thumbnail_mime_type(&path)?;
    let bytes = read_bytes(&path)?;
    let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
    Ok(Some(format!("data:{mime};base64,{encoded}")))
}

pub fn preview_thumbnail_data_url(source_path: &str) -> Result<String, String> {
    let trimmed = source_path.trim();
    if trimmed.is_empty() {
        return Err("thumbnail: Thumbnail path cannot be empty.".to_string());
    }

    let source = validate_thumbnail_source(Path::new(trimmed))?;
    let mime = thumbnail_mime_type(&source.path)?;
    let bytes = read_bytes(&source.path)?;
    let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
    Ok(format!("data:{mime};base64,{encoded}"))
}

fn is_allowed_thumbnail_extension(path: &Path) -> bool {
    let Some(extension) = path.extension().and_then(|value| value.to_str()) else {
        return false;
    };

    matches!(
        extension.to_ascii_lowercase().as_str(),
        "png" | "jpg" | "jpeg" | "gif"
    )
}

fn thumbnail_mime_type(path: &Path) -> Result<&'static str, String> {
    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .ok_or_else(|| "Thumbnail file has no extension.".to_string())?;

    match extension.to_ascii_lowercase().as_str() {
        "png" => Ok("image/png"),
        "jpg" | "jpeg" => Ok("image/jpeg"),
        "gif" => Ok("image/gif"),
        _ => Err("Thumbnail file type is not allowed.".to_string()),
    }
}

pub fn validate_thumbnail_path(thumbnail: &str) -> Result<PathBuf, String> {
    let trimmed = thumbnail.trim();
    if trimmed.is_empty() {
        return Err("Thumbnail path cannot be empty.".to_string());
    }

    let relative = PathBuf::from(trimmed);
    if relative.is_absolute() {
        return Err("Thumbnail path must be relative to the thumbnail directory.".to_string());
    }

    for component in relative.components() {
        match component {
            Component::Normal(_) => {}
            Component::CurDir
            | Component::ParentDir
            | Component::RootDir
            | Component::Prefix(_) => {
                return Err("Thumbnail path contains invalid path segments.".to_string());
            }
        }
    }

    if !is_allowed_thumbnail_extension(&relative) {
        return Err("Thumbnail file type is not allowed.".to_string());
    }

    Ok(relative)
}

fn resolve_thumbnail_path(root: &Path, thumbnail: &str) -> Result<Option<PathBuf>, String> {
    let relative = validate_thumbnail_path(thumbnail)?;

    if !root.exists() {
        return Ok(None);
    }

    let canonical_root = fs::canonicalize(root).map_err(|error| {
        format!(
            "Could not resolve thumbnail directory '{}': {error}",
            root.display()
        )
    })?;

    let resolved = root.join(&relative);
    let canonical_file = if resolved.exists() {
        fs::canonicalize(&resolved).map_err(|error| {
            format!(
                "Could not resolve thumbnail file '{}': {error}",
                resolved.display()
            )
        })?
    } else {
        let parent = resolved
            .parent()
            .ok_or_else(|| "Thumbnail path is invalid.".to_string())?;
        if !parent.exists() {
            return Ok(None);
        }
        let canonical_parent = fs::canonicalize(parent).map_err(|error| {
            format!(
                "Could not resolve thumbnail path '{}': {error}",
                parent.display()
            )
        })?;
        let file_name = resolved
            .file_name()
            .ok_or_else(|| "Thumbnail path is invalid.".to_string())?;
        canonical_parent.join(file_name)
    };

    if !canonical_file.starts_with(&canonical_root) {
        return Err("Thumbnail path is outside the allowed thumbnail directory.".to_string());
    }

    if !canonical_file.exists() {
        return Ok(None);
    }

    Ok(Some(canonical_file))
}
