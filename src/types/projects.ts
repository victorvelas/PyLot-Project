export type ViewMode = "grid" | "list";
export type SortField = "newest" | "recently_updated" | "name";
export type SortOrder = "asc" | "desc";
export type PageSize = 25 | 50 | 100;

export type ProjectType =
  | "web-django"
  | "web-flask"
  | "web-fastapi"
  | "data-science"
  | "ml-tensorflow"
  | "ml-pytorch"
  | "automation-script"
  | "package-library"
  | "other";

export const PROJECT_TYPE_OPTIONS: ReadonlyArray<{ value: ProjectType; label: string }> = [
  { value: "web-django", label: "Web app - Django" },
  { value: "web-flask", label: "Web app - Flask" },
  { value: "web-fastapi", label: "Web API - FastAPI" },
  { value: "data-science", label: "Data science / notebooks" },
  { value: "ml-tensorflow", label: "ML - TensorFlow" },
  { value: "ml-pytorch", label: "ML - PyTorch" },
  { value: "automation-script", label: "Automation / script" },
  { value: "package-library", label: "Python package/library" },
  { value: "other", label: "Other" },
];

export interface Project {
  id: string;
  name: string;
  alias: string;
  description: string;
  thumbnail: string | null;
  project_type: ProjectType;
  project_dir: string | null;
  use_git: boolean;
  git_repository_url: string | null;
  git_push_on_save: boolean;
  created_at: string;
  updated_at: string;
}

export interface ProjectListPage {
  items: Project[];
  total: number;
  page: number;
  page_size: number;
}

export interface ProjectListQuery {
  view: ViewMode;
  q: string;
  page: number;
  pageSize: PageSize;
  sort: SortField;
  order: SortOrder;
}

export const DEFAULT_PROJECT_LIST_QUERY: ProjectListQuery = {
  view: "grid",
  q: "",
  page: 1,
  pageSize: 25,
  sort: "newest",
  order: "desc",
};

export interface CreateProjectInput {
  name: string;
  alias: string;
  description: string;
  projectType: ProjectType;
  useGit: boolean;
  gitRepositoryUrl: string | null;
  gitPushOnSave: boolean;
  thumbnailSourcePath: string | null;
}

export interface UpdateProjectInput {
  name: string;
  alias: string;
  description: string;
  useGit: boolean;
  gitRepositoryUrl: string | null;
  gitPushOnSave: boolean;
  thumbnailSourcePath: string | null;
}

export interface DeleteProjectResult {
  deleted_record: boolean;
  deleted_folder: boolean;
  warning: string | null;
}

export interface GitAvailability {
  installed: boolean;
  version: string | null;
}

export interface ProjectGitStatus {
  git_initialized: boolean;
}

export interface ProjectFormValues {
  name: string;
  alias: string;
  description: string;
  thumbnailSourcePath: string | null;
  projectType: ProjectType;
  useGit: boolean;
  gitRepositoryUrl: string;
  gitPushOnSave: boolean;
}
