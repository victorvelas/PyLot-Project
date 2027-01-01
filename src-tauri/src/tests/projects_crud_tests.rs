use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::models::project::{
    CreateProjectInput, ProjectType, UpdateProjectInput, MAX_THUMBNAIL_SIZE_BYTES,
};
use crate::services::git_service::check_git_available;
use crate::services::projects_service::{
    create_project, delete_project, get_project, get_project_git_status,
    import_project_thumbnail, load_projects, open_project_folder, preview_thumbnail_data_url,
    readme_content, remove_project_git, update_project, write_readme_if_missing,
};

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

struct TestWorkspace {
    root: PathBuf,
}

impl TestWorkspace {
    fn new(name: &str) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!(
            "pylot-crud-{name}-{}-{nanos}-{counter}",
            std::process::id()
        ));
        fs::create_dir_all(&root).expect("create temp workspace");
        Self { root }
    }

    fn projects_file(&self) -> PathBuf {
        self.root.join("projects.json")
    }

    fn projects_root(&self) -> PathBuf {
        self.root.join("projects")
    }

    fn thumbnail_root(&self) -> PathBuf {
        self.projects_root().join("thumbnail")
    }

    fn source_file(&self, name: &str, bytes: &[u8]) -> PathBuf {
        let path = self.root.join(name);
        fs::write(&path, bytes).expect("write source file");
        path
    }
}

impl Drop for TestWorkspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn create_input(name: &str, alias: &str) -> CreateProjectInput {
    CreateProjectInput {
        name: name.to_string(),
        alias: alias.to_string(),
        description: String::new(),
        project_type: ProjectType::Other,
        use_git: false,
        git_repository_url: None,
        git_push_on_save: false,
        thumbnail_source_path: None,
    }
}

fn update_input(name: &str, alias: &str) -> UpdateProjectInput {
    UpdateProjectInput {
        name: name.to_string(),
        alias: alias.to_string(),
        description: String::new(),
        use_git: false,
        git_repository_url: None,
        git_push_on_save: false,
        thumbnail_source_path: None,
    }
}

fn write_v2_project(
    projects_file: &Path,
    project: &crate::models::project::Project,
) {
    let document = crate::models::project::ProjectsDocument {
        version: 2,
        projects: vec![project.clone()],
    };
    fs::write(
        projects_file,
        serde_json::to_string_pretty(&document).expect("serialize project"),
    )
    .expect("write projects file");
}

fn sample_v2_project(id: &str, name: &str, alias: &str) -> crate::models::project::Project {
    crate::models::project::Project {
        id: id.to_string(),
        name: name.to_string(),
        alias: alias.to_string(),
        description: "description".to_string(),
        thumbnail: None,
        project_type: ProjectType::WebFlask,
        project_dir: None,
        use_git: false,
        git_repository_url: None,
        git_push_on_save: false,
        created_at: "2020-01-01T00:00:00Z".to_string(),
        updated_at: "2020-01-02T00:00:00Z".to_string(),
    }
}

#[test]
fn loads_v1_projects_with_safe_defaults() {
    let ws = TestWorkspace::new("v1-compat");
    fs::write(
        ws.projects_file(),
        r#"{
            "version": 1,
            "projects": [
                {
                    "id": "legacy-1",
                    "name": "My Legacy Project",
                    "description": "Legacy description",
                    "thumbnail": null,
                    "created_at": "2026-01-01T10:00:00Z",
                    "updated_at": "2026-01-02T10:00:00Z"
                }
            ]
        }"#,
    )
    .expect("write v1 file");

    let projects = load_projects(&ws.projects_file()).expect("load v1 projects");
    assert_eq!(projects.len(), 1);
    let project = &projects[0];
    assert_eq!(project.id, "legacy-1");
    assert_eq!(project.alias, "my-legacy-project");
    assert_eq!(project.project_type, ProjectType::Other);
    assert_eq!(project.project_dir, None);
    assert!(!project.use_git);
    assert_eq!(project.git_repository_url, None);
    assert!(!project.git_push_on_save);
}

#[test]
fn loads_v2_projects_preserving_fields() {
    let ws = TestWorkspace::new("v2-read");
    let mut project = sample_v2_project("id-1", "Alpha", "alpha");
    project.thumbnail = Some("thumb.png".to_string());
    project.project_dir = Some("/tmp/projects/alpha".to_string());
    project.use_git = true;
    project.git_repository_url = Some("https://example.com/repo.git".to_string());
    project.git_push_on_save = true;
    write_v2_project(&ws.projects_file(), &project);

    let projects = load_projects(&ws.projects_file()).expect("load v2 projects");
    assert_eq!(projects, vec![project]);
}

#[test]
fn get_project_returns_project_or_not_found() {
    let ws = TestWorkspace::new("get");
    let created = create_project(
        &ws.projects_file(),
        &ws.projects_root(),
        &ws.thumbnail_root(),
        create_input("Alpha", "alpha"),
    )
    .expect("create project");

    let fetched = get_project(&ws.projects_file(), &created.id).expect("get project");
    assert_eq!(fetched, created);

    let error = get_project(&ws.projects_file(), "missing-id").expect_err("missing project");
    assert!(error.contains("not found"));
}

#[test]
fn create_project_creates_folder_readme_and_v2_record() {
    let ws = TestWorkspace::new("create");
    let mut input = create_input("My Project", "my-project");
    input.description = "A description".to_string();
    input.project_type = ProjectType::WebDjango;

    let project = create_project(
        &ws.projects_file(),
        &ws.projects_root(),
        &ws.thumbnail_root(),
        input,
    )
    .expect("create project");

    assert!(!project.id.is_empty());
    assert_eq!(project.name, "My Project");
    assert_eq!(project.alias, "my-project");
    assert_eq!(project.description, "A description");
    assert_eq!(project.project_type, ProjectType::WebDjango);
    assert_eq!(project.thumbnail, None);
    assert_eq!(
        project.project_dir,
        Some(ws.projects_root().join("my-project").to_string_lossy().to_string())
    );
    assert!(project.created_at.ends_with('Z'));
    assert_eq!(project.created_at, project.updated_at);

    let folder = ws.projects_root().join("my-project");
    assert!(folder.is_dir());
    let readme = fs::read_to_string(folder.join("README.md")).expect("read README");
    assert!(readme.starts_with("# My Project"));
    assert!(readme.lines().count() <= 4);

    let stored = load_projects(&ws.projects_file()).expect("load projects");
    assert_eq!(stored, vec![project]);

    let raw: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(ws.projects_file()).expect("read JSON"))
            .expect("parse JSON");
    assert_eq!(raw["version"], 2);
}

#[test]
fn create_project_imports_thumbnail_into_managed_directory() {
    let ws = TestWorkspace::new("create-thumb");
    let source = ws.source_file("source.PNG", b"png-bytes");
    let mut input = create_input("Alpha", "alpha");
    input.thumbnail_source_path = Some(source.to_string_lossy().to_string());

    let project = create_project(
        &ws.projects_file(),
        &ws.projects_root(),
        &ws.thumbnail_root(),
        input,
    )
    .expect("create project with thumbnail");

    let thumbnail = project.thumbnail.expect("thumbnail set");
    assert!(thumbnail.ends_with(".png"));
    assert!(!thumbnail.contains('/') && !thumbnail.contains('\\'));
    let stored_path = ws.thumbnail_root().join(&thumbnail);
    assert_eq!(fs::read(&stored_path).expect("read thumbnail"), b"png-bytes");
}

#[test]
fn create_project_rejects_invalid_input() {
    let ws = TestWorkspace::new("create-invalid");

    let mut input = create_input("", "valid-alias");
    let error = create_project(
        &ws.projects_file(),
        &ws.projects_root(),
        &ws.thumbnail_root(),
        input,
    )
    .expect_err("empty name should fail");
    assert!(error.contains("name:"));

    input = create_input("Valid Name", "");
    let error = create_project(
        &ws.projects_file(),
        &ws.projects_root(),
        &ws.thumbnail_root(),
        input,
    )
    .expect_err("empty alias should fail");
    assert!(error.contains("alias:"));

    for bad_alias in ["Bad_Alias", "UpperCase", "double--hyphen", "-start", "end-"] {
        let input = create_input("Valid Name", bad_alias);
        let error = create_project(
            &ws.projects_file(),
            &ws.projects_root(),
            &ws.thumbnail_root(),
            input,
        )
        .expect_err("invalid alias should fail");
        assert!(error.contains("alias:"), "alias {bad_alias} should fail validation");
    }

    let input = create_input("Valid Name", "thumbnail");
    let error = create_project(
        &ws.projects_file(),
        &ws.projects_root(),
        &ws.thumbnail_root(),
        input,
    )
    .expect_err("reserved alias should fail");
    assert!(error.contains("reserved"));

    let mut input = create_input("Valid Name", "valid-alias");
    input.description = "a".repeat(501);
    let error = create_project(
        &ws.projects_file(),
        &ws.projects_root(),
        &ws.thumbnail_root(),
        input,
    )
    .expect_err("long description should fail");
    assert!(error.contains("description:"));

    let mut input = create_input("Valid Name", "valid-alias");
    input.use_git = true;
    let error = create_project(
        &ws.projects_file(),
        &ws.projects_root(),
        &ws.thumbnail_root(),
        input,
    )
    .expect_err("missing repo URL should fail");
    assert!(error.contains("git_repository_url:"));

    let mut input = create_input("Valid Name", "valid-alias");
    input.thumbnail_source_path = Some(ws.source_file("bad.txt", b"text").to_string_lossy().to_string());
    let error = create_project(
        &ws.projects_file(),
        &ws.projects_root(),
        &ws.thumbnail_root(),
        input,
    )
    .expect_err("invalid thumbnail should fail");
    assert!(error.contains("thumbnail:"));

    assert!(load_projects(&ws.projects_file()).expect("load projects").is_empty());
    assert!(!ws.projects_root().join("valid-alias").exists());
}

#[test]
fn create_project_enforces_case_sensitive_uniqueness() {
    let ws = TestWorkspace::new("create-unique");

    create_project(
        &ws.projects_file(),
        &ws.projects_root(),
        &ws.thumbnail_root(),
        create_input("Alpha", "first"),
    )
    .expect("create first project");

    let error = create_project(
        &ws.projects_file(),
        &ws.projects_root(),
        &ws.thumbnail_root(),
        create_input("Alpha", "second"),
    )
    .expect_err("duplicate name should fail");
    assert!(error.contains("name:"));

    create_project(
        &ws.projects_file(),
        &ws.projects_root(),
        &ws.thumbnail_root(),
        create_input("alpha", "second"),
    )
    .expect("case-sensitive name should be allowed");

    let error = create_project(
        &ws.projects_file(),
        &ws.projects_root(),
        &ws.thumbnail_root(),
        create_input("Other Name", "first"),
    )
    .expect_err("duplicate alias should fail");
    assert!(error.contains("alias:"));
}

#[test]
fn create_project_fails_when_target_folder_already_exists() {
    let ws = TestWorkspace::new("create-folder-exists");
    fs::create_dir_all(ws.projects_root().join("taken")).expect("create existing folder");

    let error = create_project(
        &ws.projects_file(),
        &ws.projects_root(),
        &ws.thumbnail_root(),
        create_input("Taken", "taken"),
    )
    .expect_err("existing folder should fail");
    assert!(error.contains("already exists"));
    assert!(load_projects(&ws.projects_file()).expect("load").is_empty());
}

#[test]
fn update_project_updates_mutable_fields_and_preserves_immutable_fields() {
    let ws = TestWorkspace::new("update");
    let old_dir = ws.projects_root().join("alpha");
    fs::create_dir_all(old_dir.join(".git")).expect("create old folder with git metadata");
    let mut project = sample_v2_project("id-1", "Alpha", "alpha");
    project.project_dir = Some(old_dir.to_string_lossy().to_string());
    write_v2_project(&ws.projects_file(), &project);

    let mut input = update_input("Updated Alpha", "new-alias");
    input.description = "Updated description".to_string();
    input.use_git = true;
    input.git_repository_url = Some("  https://example.com/repo.git  ".to_string());
    input.git_push_on_save = true;

    let updated = update_project(
        &ws.projects_file(),
        &ws.projects_root(),
        &ws.thumbnail_root(),
        "id-1",
        input,
    )
    .expect("update");
    assert_eq!(updated.id, "id-1");
    assert_eq!(updated.name, "Updated Alpha");
    assert_eq!(updated.alias, "new-alias");
    assert_eq!(updated.description, "Updated description");
    assert_eq!(updated.project_type, ProjectType::WebFlask);
    assert_eq!(updated.project_dir, Some(old_dir.to_string_lossy().to_string()));
    assert_eq!(updated.created_at, "2020-01-01T00:00:00Z");
    assert_ne!(updated.updated_at, "2020-01-02T00:00:00Z");
    assert!(updated.use_git);
    assert_eq!(updated.git_repository_url, Some("https://example.com/repo.git".to_string()));
    assert!(updated.git_push_on_save);
    assert!(old_dir.is_dir());
    assert!(!ws.projects_root().join("new-alias").exists());

    let mut input = update_input("Updated Alpha", "new-alias");
    input.use_git = false;
    input.git_repository_url = Some("https://example.com/repo.git".to_string());
    input.git_push_on_save = true;
    let updated = update_project(
        &ws.projects_file(),
        &ws.projects_root(),
        &ws.thumbnail_root(),
        "id-1",
        input,
    )
    .expect("update");
    assert!(!updated.use_git);
    assert_eq!(updated.git_repository_url, None);
    assert!(!updated.git_push_on_save);
}

#[test]
fn update_project_enforces_uniqueness_excluding_self() {
    let ws = TestWorkspace::new("update-unique");
    let first = sample_v2_project("id-1", "Alpha", "alpha");
    let second = sample_v2_project("id-2", "Beta", "beta");
    let document = crate::models::project::ProjectsDocument {
        version: 2,
        projects: vec![first, second],
    };
    fs::write(
        ws.projects_file(),
        serde_json::to_string_pretty(&document).expect("serialize"),
    )
    .expect("write");

    update_project(
        &ws.projects_file(),
        &ws.projects_root(),
        &ws.thumbnail_root(),
        "id-1",
        update_input("Alpha", "alpha"),
    )
    .expect("same name and alias should be allowed for self");

    let error = update_project(
        &ws.projects_file(),
        &ws.projects_root(),
        &ws.thumbnail_root(),
        "id-1",
        update_input("Beta", "alpha"),
    )
    .expect_err("duplicate name should fail");
    assert!(error.contains("name:"));

    let error = update_project(
        &ws.projects_file(),
        &ws.projects_root(),
        &ws.thumbnail_root(),
        "id-1",
        update_input("Alpha", "beta"),
    )
    .expect_err("duplicate alias should fail");
    assert!(error.contains("alias:"));

    let error = update_project(
        &ws.projects_file(),
        &ws.projects_root(),
        &ws.thumbnail_root(),
        "missing",
        update_input("Gamma", "gamma"),
    )
    .expect_err("missing project should fail");
    assert!(error.contains("not found"));
}

#[test]
fn update_project_replaces_managed_thumbnail_and_removes_old() {
    let ws = TestWorkspace::new("update-thumb");
    let first_source = ws.source_file("first.png", b"first");
    let mut input = create_input("Alpha", "alpha");
    input.thumbnail_source_path = Some(first_source.to_string_lossy().to_string());
    let created = create_project(
        &ws.projects_file(),
        &ws.projects_root(),
        &ws.thumbnail_root(),
        input,
    )
    .expect("create");
    let first_thumbnail = created.thumbnail.expect("first thumbnail");

    let second_source = ws.source_file("second.jpg", b"second");
    let mut update = update_input("Alpha", "alpha");
    update.thumbnail_source_path = Some(second_source.to_string_lossy().to_string());
    let updated = update_project(
        &ws.projects_file(),
        &ws.projects_root(),
        &ws.thumbnail_root(),
        &created.id,
        update,
    )
    .expect("update thumbnail");
    let second_thumbnail = updated.thumbnail.expect("second thumbnail");

    assert_ne!(first_thumbnail, second_thumbnail);
    assert!(second_thumbnail.ends_with(".jpg"));
    assert!(ws.thumbnail_root().join(&second_thumbnail).is_file());
    assert!(!ws.thumbnail_root().join(&first_thumbnail).exists());
}

#[test]
fn update_project_does_not_remove_unmanaged_thumbnail() {
    let ws = TestWorkspace::new("update-unmanaged-thumb");
    let outside = ws.root.join("outside.png");
    fs::write(&outside, b"outside").expect("write outside file");
    let mut project = sample_v2_project("id-1", "Alpha", "alpha");
    project.thumbnail = Some("../outside.png".to_string());
    write_v2_project(&ws.projects_file(), &project);

    let source = ws.source_file("new.png", b"new");
    let mut input = update_input("Alpha", "alpha");
    input.thumbnail_source_path = Some(source.to_string_lossy().to_string());
    update_project(
        &ws.projects_file(),
        &ws.projects_root(),
        &ws.thumbnail_root(),
        "id-1",
        input,
    )
    .expect("update");

    assert!(outside.is_file());
}

#[test]
fn delete_project_removes_record_and_folder() {
    let ws = TestWorkspace::new("delete");
    let project = create_project(
        &ws.projects_file(),
        &ws.projects_root(),
        &ws.thumbnail_root(),
        create_input("Alpha", "alpha"),
    )
    .expect("create");
    let folder = ws.projects_root().join("alpha");
    assert!(folder.is_dir());

    let result =
        delete_project(&ws.projects_file(), &ws.projects_root(), &project.id).expect("delete");
    assert!(result.deleted_record);
    assert!(result.deleted_folder);
    assert_eq!(result.warning, None);
    assert!(!folder.exists());
    assert!(load_projects(&ws.projects_file()).expect("load").is_empty());
}

#[test]
fn delete_project_succeeds_when_folder_is_missing() {
    let ws = TestWorkspace::new("delete-missing-folder");
    let project = create_project(
        &ws.projects_file(),
        &ws.projects_root(),
        &ws.thumbnail_root(),
        create_input("Alpha", "alpha"),
    )
    .expect("create");
    fs::remove_dir_all(ws.projects_root().join("alpha")).expect("remove folder");

    let result =
        delete_project(&ws.projects_file(), &ws.projects_root(), &project.id).expect("delete");
    assert!(result.deleted_record);
    assert!(!result.deleted_folder);
    assert_eq!(result.warning, None);
    assert!(load_projects(&ws.projects_file()).expect("load").is_empty());
}

#[test]
fn delete_project_returns_warning_when_folder_cannot_be_removed() {
    let ws = TestWorkspace::new("delete-warning");
    let outside = ws.root.join("outside-project");
    fs::create_dir_all(&outside).expect("create outside folder");
    let mut project = sample_v2_project("id-1", "Alpha", "alpha");
    project.project_dir = Some(outside.to_string_lossy().to_string());
    write_v2_project(&ws.projects_file(), &project);

    let result =
        delete_project(&ws.projects_file(), &ws.projects_root(), &project.id).expect("delete");
    assert!(result.deleted_record);
    assert!(!result.deleted_folder);
    let warning = result.warning.expect("warning");
    assert!(warning.contains("directory is stuck"));
    assert!(outside.is_dir());
    assert!(load_projects(&ws.projects_file()).expect("load").is_empty());
}

#[test]
fn delete_project_never_removes_managed_thumbnail_directory() {
    let ws = TestWorkspace::new("delete-thumbnail-guard");
    let thumbnail_dir = ws.thumbnail_root();
    fs::create_dir_all(&thumbnail_dir).expect("create thumbnail dir");
    let thumbnail_file = thumbnail_dir.join("kept.png");
    fs::write(&thumbnail_file, b"keep").expect("write thumbnail");
    let mut project = sample_v2_project("id-1", "Alpha", "alpha");
    project.project_dir = Some(thumbnail_dir.to_string_lossy().to_string());
    write_v2_project(&ws.projects_file(), &project);

    let result =
        delete_project(&ws.projects_file(), &ws.projects_root(), &project.id).expect("delete");
    assert!(result.deleted_record);
    assert!(!result.deleted_folder);
    assert!(result.warning.is_some());
    assert!(thumbnail_file.is_file());
}

#[test]
fn import_project_thumbnail_validates_and_stores() {
    let ws = TestWorkspace::new("import-thumb");
    let empty_error = import_project_thumbnail(&ws.thumbnail_root(), "   ").expect_err("empty");
    assert!(empty_error.contains("thumbnail:"));

    let missing_error =
        import_project_thumbnail(&ws.thumbnail_root(), &ws.root.join("missing.png").to_string_lossy())
            .expect_err("missing");
    assert!(missing_error.contains("thumbnail:"));

    let text_file = ws.source_file("thumb.txt", b"text");
    let extension_error =
        import_project_thumbnail(&ws.thumbnail_root(), &text_file.to_string_lossy())
            .expect_err("bad extension");
    assert!(extension_error.contains("not allowed"));

    let oversized = ws.root.join("oversized.png");
    let file = fs::File::create(&oversized).expect("create oversized");
    file.set_len(MAX_THUMBNAIL_SIZE_BYTES + 1).expect("set oversized length");
    drop(file);
    let size_error = import_project_thumbnail(&ws.thumbnail_root(), &oversized.to_string_lossy())
        .expect_err("oversized");
    assert!(size_error.contains("100 MB"));

    let valid = ws.source_file("valid.JPG", b"jpeg-bytes");
    let relative = import_project_thumbnail(&ws.thumbnail_root(), &valid.to_string_lossy())
        .expect("import thumbnail");
    assert!(relative.ends_with(".jpg"));
    assert!(!relative.contains('/') && !relative.contains('\\'));
    assert_eq!(
        fs::read(ws.thumbnail_root().join(&relative)).expect("read stored thumbnail"),
        b"jpeg-bytes"
    );
}

#[test]
fn open_project_folder_validates_project_and_folder() {
    let ws = TestWorkspace::new("open-folder");
    fs::create_dir_all(ws.projects_root()).expect("create projects root");

    let missing_error = open_project_folder(&ws.projects_file(), &ws.projects_root(), "missing")
        .expect_err("missing project");
    assert!(missing_error.contains("not found"));

    let mut project = sample_v2_project("p1", "Project", "project");
    write_v2_project(&ws.projects_file(), &project);
    let no_dir_error = open_project_folder(&ws.projects_file(), &ws.projects_root(), "p1")
        .expect_err("missing project dir");
    assert!(no_dir_error.contains("not available"));

    let outside = ws.root.join("outside-folder");
    fs::create_dir_all(&outside).expect("create outside folder");
    project.project_dir = Some(outside.to_string_lossy().to_string());
    write_v2_project(&ws.projects_file(), &project);
    let outside_error = open_project_folder(&ws.projects_file(), &ws.projects_root(), "p1")
        .expect_err("outside dir");
    assert!(outside_error.contains("outside"));
}

#[test]
fn preview_thumbnail_returns_data_url_and_validates() {
    let ws = TestWorkspace::new("preview-thumb");

    let empty_error = preview_thumbnail_data_url("   ").expect_err("empty preview");
    assert!(empty_error.starts_with("thumbnail:"));

    let text_file = ws.source_file("thumb.txt", b"text");
    let extension_error =
        preview_thumbnail_data_url(&text_file.to_string_lossy()).expect_err("bad extension");
    assert!(extension_error.starts_with("thumbnail:"));
    assert!(extension_error.contains("not allowed"));

    let valid = ws.source_file("preview.PNG", b"png-bytes");
    let data_url = preview_thumbnail_data_url(&valid.to_string_lossy()).expect("preview image");
    assert_eq!(data_url, "data:image/png;base64,cG5nLWJ5dGVz");
}

#[test]
fn write_readme_if_missing_does_not_overwrite_existing_readme() {
    let ws = TestWorkspace::new("readme");
    let folder = ws.root.join("project");
    fs::create_dir_all(&folder).expect("create folder");

    let created = write_readme_if_missing(&folder, ProjectType::WebFastapi, "Alpha")
        .expect("write readme");
    assert!(created);
    let content = fs::read_to_string(folder.join("README.md")).expect("read README");
    assert_eq!(content, readme_content(ProjectType::WebFastapi, "Alpha"));

    fs::write(folder.join("README.md"), "custom readme").expect("overwrite README");
    let created = write_readme_if_missing(&folder, ProjectType::WebFastapi, "Alpha")
        .expect("readme already exists");
    assert!(!created);
    assert_eq!(
        fs::read_to_string(folder.join("README.md")).expect("read README"),
        "custom readme"
    );
}

#[test]
fn readme_content_is_type_specific_and_short() {
    let types = [
        ProjectType::WebDjango,
        ProjectType::WebFlask,
        ProjectType::WebFastapi,
        ProjectType::DataScience,
        ProjectType::MlTensorflow,
        ProjectType::MlPytorch,
        ProjectType::AutomationScript,
        ProjectType::PackageLibrary,
        ProjectType::Other,
    ];
    let mut contents = std::collections::HashSet::new();

    for project_type in types {
        let content = readme_content(project_type, "My Project");
        assert!(content.starts_with("# My Project"));
        assert!(content.lines().count() <= 4);
        contents.insert(content);
    }

    assert_eq!(contents.len(), types.len());
}

#[test]
fn check_git_available_returns_consistently() {
    let availability = check_git_available().expect("git availability check should not fail");
    if availability.installed {
        assert!(availability.version.is_some());
    } else {
        assert!(availability.version.is_none());
    }
}

fn git_is_available() -> bool {
    check_git_available()
        .map(|availability| availability.installed)
        .unwrap_or(false)
}

fn git_output(directory: &Path, args: &[&str]) -> String {
    let output = std::process::Command::new("git")
        .args(args)
        .current_dir(directory)
        .output()
        .expect("run git");
    assert!(
        output.status.success(),
        "git {:?} failed: {}",
        args,
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

#[test]
fn create_project_with_git_bootstraps_repository() {
    if !git_is_available() {
        return;
    }

    let ws = TestWorkspace::new("create-git");
    let mut input = create_input("My Project", "my-project");
    input.use_git = true;
    input.git_repository_url = Some("https://example.com/repo.git".to_string());
    input.git_push_on_save = false;

    let project = create_project(
        &ws.projects_file(),
        &ws.projects_root(),
        &ws.thumbnail_root(),
        input,
    )
    .expect("create project with git");

    let folder = ws.projects_root().join("my-project");
    assert!(folder.join(".git").is_dir());
    assert!(project.use_git);
    assert_eq!(
        git_output(&folder, &["remote", "get-url", "origin"]),
        "https://example.com/repo.git"
    );
    assert_eq!(
        git_output(&folder, &["log", "-1", "--pretty=%s"]),
        "Repository initialization"
    );
    assert!(
        fs::read_to_string(folder.join("README.md"))
            .expect("read README")
            .starts_with("# My Project")
    );

    let status = get_project_git_status(&ws.projects_file(), &ws.projects_root(), &project.id)
        .expect("git status");
    assert!(status.git_initialized);
}

#[test]
fn create_project_with_git_push_on_save_pushes_to_remote() {
    if !git_is_available() {
        return;
    }

    let ws = TestWorkspace::new("create-git-push");
    let bare = ws.root.join("remote.git");
    fs::create_dir_all(&bare).expect("create bare folder");
    let init = std::process::Command::new("git")
        .args(["init", "--bare"])
        .arg(&bare)
        .output()
        .expect("init bare repo");
    assert!(init.status.success(), "bare init failed");

    let remote_url = bare.to_string_lossy().replace('\\', "/");
    let mut input = create_input("Pushed", "pushed");
    input.use_git = true;
    input.git_repository_url = Some(remote_url);
    input.git_push_on_save = true;

    create_project(
        &ws.projects_file(),
        &ws.projects_root(),
        &ws.thumbnail_root(),
        input,
    )
    .expect("create project with push on save");

    let folder = ws.projects_root().join("pushed");
    let branch = git_output(&folder, &["rev-parse", "--abbrev-ref", "HEAD"]);
    let verify = std::process::Command::new("git")
        .arg("--git-dir")
        .arg(&bare)
        .args(["rev-parse", "--verify", &format!("refs/heads/{branch}")])
        .output()
        .expect("verify pushed ref");
    assert!(verify.status.success(), "branch was not pushed to remote");
}

#[test]
fn update_project_transition_to_git_bootstraps_repository_without_replacing_readme() {
    if !git_is_available() {
        return;
    }

    let ws = TestWorkspace::new("update-git-transition");
    let project = create_project(
        &ws.projects_file(),
        &ws.projects_root(),
        &ws.thumbnail_root(),
        create_input("Alpha", "alpha"),
    )
    .expect("create project");
    let folder = ws.projects_root().join("alpha");
    fs::write(folder.join("README.md"), "custom readme").expect("overwrite README");

    let mut input = update_input("Alpha", "alpha");
    input.use_git = true;
    input.git_repository_url = Some("https://example.com/repo.git".to_string());
    let updated = update_project(
        &ws.projects_file(),
        &ws.projects_root(),
        &ws.thumbnail_root(),
        &project.id,
        input,
    )
    .expect("update with git");

    assert!(updated.use_git);
    assert!(folder.join(".git").is_dir());
    assert_eq!(
        fs::read_to_string(folder.join("README.md")).expect("read README"),
        "custom readme"
    );
    assert_eq!(
        git_output(&folder, &["remote", "get-url", "origin"]),
        "https://example.com/repo.git"
    );
    let stored = load_projects(&ws.projects_file()).expect("load projects");
    assert_eq!(stored, vec![updated]);
}

#[test]
fn update_project_git_transition_fails_without_folder_and_keeps_record() {
    if !git_is_available() {
        return;
    }

    let ws = TestWorkspace::new("update-git-missing-folder");
    let project = sample_v2_project("id-1", "Alpha", "alpha");
    write_v2_project(&ws.projects_file(), &project);

    let mut input = update_input("Alpha", "alpha");
    input.use_git = true;
    input.git_repository_url = Some("https://example.com/repo.git".to_string());
    let error = update_project(
        &ws.projects_file(),
        &ws.projects_root(),
        &ws.thumbnail_root(),
        "id-1",
        input,
    )
    .expect_err("missing folder should fail");
    assert!(error.contains("git initialization failed"));

    let stored = load_projects(&ws.projects_file()).expect("load projects");
    assert_eq!(stored, vec![project]);
}

#[test]
fn remove_project_git_removes_only_git_metadata_and_clears_fields() {
    if !git_is_available() {
        return;
    }

    let ws = TestWorkspace::new("remove-git");
    let mut input = create_input("Alpha", "alpha");
    input.use_git = true;
    input.git_repository_url = Some("https://example.com/repo.git".to_string());
    let project = create_project(
        &ws.projects_file(),
        &ws.projects_root(),
        &ws.thumbnail_root(),
        input,
    )
    .expect("create with git");
    let folder = ws.projects_root().join("alpha");
    fs::write(folder.join("notes.txt"), "keep me").expect("write extra file");

    let removed = remove_project_git(&ws.projects_file(), &ws.projects_root(), &project.id)
        .expect("remove git");

    assert!(!removed.use_git);
    assert_eq!(removed.git_repository_url, None);
    assert!(!removed.git_push_on_save);
    assert!(!folder.join(".git").exists());
    assert!(folder.join("README.md").is_file());
    assert!(folder.join("notes.txt").is_file());

    let stored = load_projects(&ws.projects_file()).expect("load projects");
    assert_eq!(stored, vec![removed]);
    let status = get_project_git_status(&ws.projects_file(), &ws.projects_root(), &project.id)
        .expect("git status");
    assert!(!status.git_initialized);
}

#[test]
fn remove_project_git_rejects_unmanaged_folder_and_keeps_state() {
    let ws = TestWorkspace::new("remove-git-outside");
    fs::create_dir_all(ws.projects_root()).expect("create projects root");
    let outside = ws.root.join("outside-project");
    fs::create_dir_all(outside.join(".git")).expect("create outside git dir");
    fs::write(outside.join(".git").join("HEAD"), "ref").expect("write git file");

    let mut project = sample_v2_project("id-1", "Alpha", "alpha");
    project.project_dir = Some(outside.to_string_lossy().to_string());
    project.use_git = true;
    project.git_repository_url = Some("https://example.com/repo.git".to_string());
    project.git_push_on_save = true;
    write_v2_project(&ws.projects_file(), &project);

    let error = remove_project_git(&ws.projects_file(), &ws.projects_root(), "id-1")
        .expect_err("outside folder should fail");
    assert!(error.contains("outside the managed projects directory"));
    assert!(outside.join(".git").is_dir());

    let stored = load_projects(&ws.projects_file()).expect("load projects");
    assert_eq!(stored, vec![project]);
}

#[test]
fn get_project_git_status_reports_false_for_missing_folder() {
    let ws = TestWorkspace::new("git-status-missing");
    let project = sample_v2_project("id-1", "Alpha", "alpha");
    write_v2_project(&ws.projects_file(), &project);

    let status = get_project_git_status(&ws.projects_file(), &ws.projects_root(), "id-1")
        .expect("status for legacy project");
    assert!(!status.git_initialized);
}

#[test]
fn bootstrap_project_git_is_idempotent_for_remote_and_commit() {
    if !git_is_available() {
        return;
    }

    let ws = TestWorkspace::new("git-idempotent");
    let folder = ws.root.join("project");
    fs::create_dir_all(&folder).expect("create project folder");
    let readme = "# Project\n\nIntro line.\n";

    crate::services::git_service::bootstrap_project_git(
        &folder,
        "https://example.com/one.git",
        false,
        readme,
    )
    .expect("first bootstrap");
    crate::services::git_service::bootstrap_project_git(
        &folder,
        "https://example.com/two.git",
        false,
        readme,
    )
    .expect("second bootstrap");

    assert_eq!(
        git_output(&folder, &["remote", "get-url", "origin"]),
        "https://example.com/two.git"
    );
    assert_eq!(git_output(&folder, &["rev-list", "--count", "HEAD"]), "1");
    assert_eq!(
        git_output(&folder, &["log", "-1", "--pretty=%s"]),
        "Repository initialization"
    );
    assert_eq!(
        fs::read_to_string(folder.join("README.md")).expect("read README"),
        readme
    );
}

#[test]
fn remove_project_git_dir_handles_missing_metadata_and_keeps_other_files() {
    let ws = TestWorkspace::new("git-remove-dir");
    let folder = ws.root.join("project");
    fs::create_dir_all(&folder).expect("create project folder");

    crate::services::git_service::remove_project_git_dir(&folder).expect("missing git is ok");

    fs::create_dir_all(folder.join(".git")).expect("create fake git dir");
    fs::write(folder.join(".git").join("HEAD"), "ref: refs/heads/main").expect("write git file");
    fs::write(folder.join("keep.txt"), "keep").expect("write keep file");

    crate::services::git_service::remove_project_git_dir(&folder).expect("remove git dir");
    assert!(!folder.join(".git").exists());
    assert!(folder.join("keep.txt").is_file());
}
