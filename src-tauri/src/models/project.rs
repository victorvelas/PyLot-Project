use serde::{Deserialize, Serialize};

pub const DEFAULT_PAGE_SIZE: usize = 25;
pub const ALLOWED_PAGE_SIZES: [usize; 3] = [25, 50, 100];
pub const MAX_DESCRIPTION_LENGTH: usize = 500;
pub const MAX_THUMBNAIL_SIZE_BYTES: u64 = 100 * 1024 * 1024;
pub const PROJECTS_DOCUMENT_VERSION: u32 = 2;
pub const SUPPORTED_DOCUMENT_VERSIONS: [u32; 2] = [1, 2];
pub const README_FILE_NAME: &str = "README.md";

#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum ProjectType {
    WebDjango,
    WebFlask,
    WebFastapi,
    DataScience,
    MlTensorflow,
    MlPytorch,
    AutomationScript,
    PackageLibrary,
    #[default]
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Project {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub alias: String,
    pub description: String,
    #[serde(default)]
    pub thumbnail: Option<String>,
    #[serde(default)]
    pub project_type: ProjectType,
    #[serde(default)]
    pub project_dir: Option<String>,
    #[serde(default)]
    pub use_git: bool,
    #[serde(default)]
    pub git_repository_url: Option<String>,
    #[serde(default)]
    pub git_push_on_save: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ProjectsDocument {
    pub version: u32,
    #[serde(default)]
    pub projects: Vec<Project>,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CreateProjectInput {
    pub name: String,
    pub alias: String,
    #[serde(default)]
    pub description: String,
    pub project_type: ProjectType,
    #[serde(default)]
    pub use_git: bool,
    #[serde(default)]
    pub git_repository_url: Option<String>,
    #[serde(default)]
    pub git_push_on_save: bool,
    #[serde(default)]
    pub thumbnail_source_path: Option<String>,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProjectInput {
    pub name: String,
    pub alias: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub use_git: bool,
    #[serde(default)]
    pub git_repository_url: Option<String>,
    #[serde(default)]
    pub git_push_on_save: bool,
    #[serde(default)]
    pub thumbnail_source_path: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
pub struct DeleteProjectResult {
    pub deleted_record: bool,
    pub deleted_folder: bool,
    pub warning: Option<String>,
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
