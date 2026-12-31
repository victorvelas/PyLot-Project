use base64::Engine;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Component, Path, PathBuf};
use tauri::Manager;

const STORAGE_DIR_NAME: &str = "PyLotProjects";
const PROJECTS_FILE_NAME: &str = "projects.json";
const THUMBNAIL_DIR: &str = "projects/thumbnail";
const SUPPORTED_VERSION: u32 = 1;
const DEFAULT_PAGE_SIZE: usize = 25;
const ALLOWED_PAGE_SIZES: [usize; 3] = [25, 50, 100];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Project {
    pub id: String,
    pub name: String,
    pub description: String,
    #[serde(default)]
    pub thumbnail: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
struct ProjectsDocument {
    version: u32,
    #[serde(default)]
    projects: Vec<Project>,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SortField {
    Newest,
    RecentlyUpdated,
    Name,
}

#[derive(Debug, Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SortOrder {
    Asc,
    Desc,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ProjectListPage {
    pub items: Vec<Project>,
    pub total: usize,
    pub page: usize,
    pub page_size: usize,
}

fn storage_root(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let app_data_dir = app
        .path()
        .app_data_dir()
        .map_err(|error| format!("Could not resolve application data directory: {error}"))?;
    Ok(app_data_dir.join(STORAGE_DIR_NAME))
}

fn projects_file_path(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    Ok(storage_root(app)?.join(PROJECTS_FILE_NAME))
}

fn normalize_page_size(page_size: usize) -> usize {
    if ALLOWED_PAGE_SIZES.contains(&page_size) {
        page_size
    } else {
        DEFAULT_PAGE_SIZE
    }
}

fn normalize_page(page: usize) -> usize {
    if page == 0 { 1 } else { page }
}

fn read_projects(path: &Path) -> Result<Vec<Project>, String> {
    if !path.exists() {
        return Ok(Vec::new());
    }

    let content = fs::read_to_string(path).map_err(|error| {
        format!(
            "Could not read projects file '{}': {error}",
            path.display()
        )
    })?;

    let document: ProjectsDocument = serde_json::from_str(&content).map_err(|error| {
        format!(
            "Projects file '{}' contains invalid JSON: {error}",
            path.display()
        )
    })?;

    if document.version != SUPPORTED_VERSION {
        return Err(format!(
            "Unsupported projects file version {}. Expected version {}.",
            document.version, SUPPORTED_VERSION
        ));
    }

    Ok(document.projects)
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
            SortField::Name => left
                .name
                .to_lowercase()
                .cmp(&right.name.to_lowercase()),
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

fn paginate_projects(
    mut projects: Vec<Project>,
    query: Option<String>,
    page: usize,
    page_size: usize,
    sort: SortField,
    order: SortOrder,
) -> ProjectListPage {
    let normalized_query = query.unwrap_or_default().trim().to_lowercase();
    let page_size = normalize_page_size(page_size);
    let requested_page = normalize_page(page);

    projects.retain(|project| matches_query(project, &normalized_query));
    sort_projects(&mut projects, sort, order);

    let total = projects.len();
    let total_pages = if total == 0 {
        1
    } else {
        total.div_ceil(page_size)
    };
    let current_page = requested_page.min(total_pages);
    let start = (current_page - 1) * page_size;

    let items = if start >= total {
        Vec::new()
    } else {
        projects.into_iter().skip(start).take(page_size).collect()
    };

    ProjectListPage {
        items,
        total,
        page: current_page,
        page_size,
    }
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

fn validate_thumbnail_path(thumbnail: &str) -> Result<PathBuf, String> {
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

fn resolve_thumbnail_path(app: &tauri::AppHandle, thumbnail: &str) -> Result<PathBuf, String> {
    let relative = validate_thumbnail_path(thumbnail)?;
    let root = storage_root(app)?.join(THUMBNAIL_DIR);

    let resolved = root.join(&relative);
    let canonical_root = if root.exists() {
        fs::canonicalize(&root).map_err(|error| {
            format!(
                "Could not resolve thumbnail directory '{}': {error}",
                root.display()
            )
        })?
    } else {
        // No thumbnail directory yet means no valid thumbnails.
        return Err("__THUMBNAIL_NOT_FOUND__".to_string());
    };

    // For missing file, we still need to ensure it would be inside root; canonicalize parent.
    let canonical_file = if resolved.exists() {
        fs::canonicalize(&resolved).map_err(|error| {
            format!(
                "Could not resolve thumbnail file '{}': {error}",
                resolved.display()
            )
        })?
    } else {
        // Resolve via existing ancestor to prevent traversal with non-existing segments.
        let parent = resolved
            .parent()
            .ok_or_else(|| "Thumbnail path is invalid.".to_string())?;
        if !parent.exists() {
            return Err("__THUMBNAIL_NOT_FOUND__".to_string());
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

    Ok(canonical_file)
}

fn read_thumbnail_data_url(path: &Path) -> Result<Option<String>, String> {
    if !path.exists() {
        return Ok(None);
    }

    let mime = thumbnail_mime_type(path)?;
    let bytes = fs::read(path).map_err(|error| {
        format!(
            "Could not read thumbnail file '{}': {error}",
            path.display()
        )
    })?;
    let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
    Ok(Some(format!("data:{mime};base64,{encoded}")))
}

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
    let projects = read_projects(&path)?;
    Ok(paginate_projects(projects, query, page, page_size, sort, order))
}

#[tauri::command]
pub fn get_project_thumbnail(
    app: tauri::AppHandle,
    thumbnail: String,
) -> Result<Option<String>, String> {
    let path = match resolve_thumbnail_path(&app, &thumbnail) {
        Ok(path) => path,
        Err(error) if error == "__THUMBNAIL_NOT_FOUND__" => return Ok(None),
        Err(error) => return Err(error),
    };

    read_thumbnail_data_url(&path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_project(id: &str, name: &str, created_at: &str, updated_at: &str) -> Project {
        Project {
            id: id.to_string(),
            name: name.to_string(),
            description: format!("Description for {name}"),
            thumbnail: None,
            created_at: created_at.to_string(),
            updated_at: updated_at.to_string(),
        }
    }

    fn sample_projects() -> Vec<Project> {
        vec![
            sample_project("1", "Alpha", "2026-01-01T10:00:00Z", "2026-01-03T10:00:00Z"),
            sample_project("2", "beta", "2026-01-02T10:00:00Z", "2026-01-01T10:00:00Z"),
            sample_project("3", "Gamma", "2026-01-03T10:00:00Z", "2026-01-02T10:00:00Z"),
        ]
    }

    #[test]
    fn read_projects_returns_empty_when_file_is_missing() {
        let path = PathBuf::from("C:/definitely/missing/projects.json");
        let projects = read_projects(&path).expect("missing file should return empty list");
        assert!(projects.is_empty());
    }

    #[test]
    fn read_projects_rejects_invalid_json() {
        let temp_dir = std::env::temp_dir().join(format!("pylot-test-{}", uuid_like()));
        fs::create_dir_all(&temp_dir).expect("temp dir");
        let file = temp_dir.join("projects.json");
        fs::write(&file, "{not json}").expect("write");
        let error = read_projects(&file).expect_err("invalid json should fail");
        assert!(error.contains("invalid JSON"));
        let _ = fs::remove_dir_all(temp_dir);
    }

    #[test]
    fn read_projects_rejects_unsupported_version() {
        let temp_dir = std::env::temp_dir().join(format!("pylot-test-{}", uuid_like()));
        fs::create_dir_all(&temp_dir).expect("temp dir");
        let file = temp_dir.join("projects.json");
        fs::write(&file, r#"{"version":2,"projects":[]}"#).expect("write");
        let error = read_projects(&file).expect_err("unsupported version should fail");
        assert!(error.contains("Unsupported projects file version 2"));
        let _ = fs::remove_dir_all(temp_dir);
    }

    #[test]
    fn filters_by_trimmed_case_insensitive_name() {
        let page = paginate_projects(
            sample_projects(),
            Some("  ALP  ".to_string()),
            1,
            25,
            SortField::Newest,
            SortOrder::Desc,
        );
        assert_eq!(page.total, 1);
        assert_eq!(page.items[0].name, "Alpha");
    }

    #[test]
    fn sorts_by_name_case_insensitive_asc() {
        let page = paginate_projects(
            sample_projects(),
            None,
            1,
            25,
            SortField::Name,
            SortOrder::Asc,
        );
        let names: Vec<String> = page.items.into_iter().map(|p| p.name).collect();
        assert_eq!(names, vec!["Alpha", "beta", "Gamma"]);
    }

    #[test]
    fn sorts_by_created_at_desc_by_default_semantics() {
        let page = paginate_projects(
            sample_projects(),
            None,
            1,
            25,
            SortField::Newest,
            SortOrder::Desc,
        );
        let ids: Vec<String> = page.items.into_iter().map(|p| p.id).collect();
        assert_eq!(ids, vec!["3", "2", "1"]);
    }

    #[test]
    fn sorts_by_updated_at_asc() {
        let page = paginate_projects(
            sample_projects(),
            None,
            1,
            25,
            SortField::RecentlyUpdated,
            SortOrder::Asc,
        );
        let ids: Vec<String> = page.items.into_iter().map(|p| p.id).collect();
        assert_eq!(ids, vec!["2", "3", "1"]);
    }

    #[test]
    fn paginates_and_clamps_page() {
        let projects = (1..=30)
            .map(|index| {
                sample_project(
                    &index.to_string(),
                    &format!("Project {index:02}"),
                    &format!("2026-01-{:02}T10:00:00Z", index % 28 + 1),
                    &format!("2026-01-{:02}T10:00:00Z", index % 28 + 1),
                )
            })
            .collect();
        let page = paginate_projects(projects, None, 9, 25, SortField::Name, SortOrder::Asc);
        assert_eq!(page.total, 30);
        assert_eq!(page.page, 2);
        assert_eq!(page.page_size, 25);
        assert_eq!(page.items.len(), 5);
    }

    #[test]
    fn invalid_page_size_falls_back_to_default() {
        let page = paginate_projects(sample_projects(), None, 1, 10, SortField::Name, SortOrder::Asc);
        assert_eq!(page.page_size, 25);
    }

    #[test]
    fn validates_thumbnail_path_rejects_traversal_and_extensions() {
        assert!(validate_thumbnail_path("../secret.png").is_err());
        assert!(validate_thumbnail_path("/etc/passwd.png").is_err());
        assert!(validate_thumbnail_path("C:/temp/a.png").is_err());
        assert!(validate_thumbnail_path("thumb.txt").is_err());
        assert!(validate_thumbnail_path("nested/ok.png").is_ok());
        assert!(validate_thumbnail_path("ok.JPG").is_ok());
    }

    fn uuid_like() -> String {
        use std::time::{SystemTime, UNIX_EPOCH};
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        format!("{}-{nanos}", std::process::id())
    }
}
