use base64::Engine;
use std::fs;
use std::path::{Component, Path, PathBuf};

use crate::models::project::{Project, ProjectListPage, ProjectsDocument, SortField, SortOrder};
use crate::utilities::json_utilities::{read_bytes, read_text_file};
use crate::utilities::pagination_utilities::paginate;

const SUPPORTED_VERSION: u32 = 1;

pub fn load_projects(path: &Path) -> Result<Vec<Project>, String> {
    let Some(content) = read_text_file(path)? else {
        return Ok(Vec::new());
    };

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
