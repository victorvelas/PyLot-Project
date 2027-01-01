use std::fs;
use std::path::PathBuf;

use crate::models::project::{Project, ProjectType, SortField, SortOrder};
use crate::services::projects_service::{load_projects, query_projects, validate_thumbnail_path};

fn sample_project(id: &str, name: &str, created_at: &str, updated_at: &str) -> Project {
    Project {
        id: id.to_string(),
        name: name.to_string(),
        alias: name.to_lowercase(),
        description: format!("Description for {name}"),
        thumbnail: None,
        project_type: ProjectType::Other,
        project_dir: None,
        use_git: false,
        git_repository_url: None,
        git_push_on_save: false,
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

fn temp_file_path(name: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    std::env::temp_dir().join(format!("pylot-{name}-{}-{nanos}.json", std::process::id()))
}

#[test]
fn read_projects_returns_empty_when_file_is_missing() {
    let path = PathBuf::from("C:/definitely/missing/projects.json");
    let projects = load_projects(&path).expect("missing file should return empty list");
    assert!(projects.is_empty());
}

#[test]
fn read_projects_rejects_invalid_json() {
    let file = temp_file_path("invalid-json");
    fs::write(&file, "{not json}").expect("write temp json");
    let error = load_projects(&file).expect_err("invalid json should fail");
    assert!(error.contains("invalid JSON"));
    let _ = fs::remove_file(file);
}

#[test]
fn read_projects_rejects_unsupported_version() {
    let file = temp_file_path("bad-version");
    fs::write(&file, r#"{"version":3,"projects":[]}"#).expect("write temp json");
    let error = load_projects(&file).expect_err("unsupported version should fail");
    assert!(error.contains("Unsupported projects file version 3"));
    let _ = fs::remove_file(file);
}

#[test]
fn filters_by_trimmed_case_insensitive_name() {
    let page = query_projects(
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
    let page = query_projects(sample_projects(), None, 1, 25, SortField::Name, SortOrder::Asc);
    let names: Vec<String> = page.items.into_iter().map(|project| project.name).collect();
    assert_eq!(names, vec!["Alpha", "beta", "Gamma"]);
}

#[test]
fn sorts_by_created_at_desc_by_default_semantics() {
    let page = query_projects(
        sample_projects(),
        None,
        1,
        25,
        SortField::Newest,
        SortOrder::Desc,
    );
    let ids: Vec<String> = page.items.into_iter().map(|project| project.id).collect();
    assert_eq!(ids, vec!["3", "2", "1"]);
}

#[test]
fn sorts_by_updated_at_asc() {
    let page = query_projects(
        sample_projects(),
        None,
        1,
        25,
        SortField::RecentlyUpdated,
        SortOrder::Asc,
    );
    let ids: Vec<String> = page.items.into_iter().map(|project| project.id).collect();
    assert_eq!(ids, vec!["2", "3", "1"]);
}

#[test]
fn paginates_and_clamps_page() {
    let projects = (1..=30)
        .map(|index| {
            sample_project(
                &index.to_string(),
                &format!("Project {index:02}"),
                &format!("2026-01-{:02}T10:00:00Z", (index % 28) + 1),
                &format!("2026-01-{:02}T10:00:00Z", (index % 28) + 1),
            )
        })
        .collect();
    let page = query_projects(projects, None, 9, 25, SortField::Name, SortOrder::Asc);
    assert_eq!(page.total, 30);
    assert_eq!(page.page, 2);
    assert_eq!(page.page_size, 25);
    assert_eq!(page.items.len(), 5);
}

#[test]
fn invalid_page_size_falls_back_to_default() {
    let page = query_projects(sample_projects(), None, 1, 10, SortField::Name, SortOrder::Asc);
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
