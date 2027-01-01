import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import type {
  CreateProjectInput,
  DeleteProjectResult,
  GitAvailability,
  Project,
  ProjectGitStatus,
  ProjectListPage,
  ProjectListQuery,
  UpdateProjectInput,
} from "../types/projects";

export async function listProjects(
  params: ProjectListQuery,
): Promise<ProjectListPage> {
  return invoke<ProjectListPage>("list_projects", {
    query: params.q,
    page: params.page,
    pageSize: params.pageSize,
    sort: params.sort,
    order: params.order,
  });
}

export async function getProject(projectId: string): Promise<Project> {
  return invoke<Project>("get_project", { projectId });
}

export async function createProject(input: CreateProjectInput): Promise<Project> {
  return invoke<Project>("create_project", { input });
}

export async function updateProject(
  projectId: string,
  input: UpdateProjectInput,
): Promise<Project> {
  return invoke<Project>("update_project", { projectId, input });
}

export async function deleteProject(projectId: string): Promise<DeleteProjectResult> {
  return invoke<DeleteProjectResult>("delete_project", { projectId });
}

export async function getProjectThumbnail(
  thumbnail: string,
): Promise<string | null> {
  return invoke<string | null>("get_project_thumbnail", { thumbnail });
}

export async function previewProjectThumbnail(sourcePath: string): Promise<string> {
  return invoke<string>("preview_project_thumbnail", { sourcePath });
}

export async function checkGitAvailable(): Promise<GitAvailability> {
  return invoke<GitAvailability>("check_git_available");
}

export async function getProjectGitStatus(projectId: string): Promise<ProjectGitStatus> {
  return invoke<ProjectGitStatus>("get_project_git_status", { projectId });
}

export async function removeProjectGit(projectId: string): Promise<Project> {
  return invoke<Project>("remove_project_git", { projectId });
}

export async function openProjectFolder(projectId: string): Promise<void> {
  return invoke<void>("open_project_folder", { projectId });
}

export async function pickThumbnailFile(): Promise<string | null> {
  const selected = await open({
    multiple: false,
    directory: false,
    filters: [
      {
        name: "Images",
        extensions: ["png", "jpg", "jpeg", "gif"],
      },
    ],
  });
  return typeof selected === "string" ? selected : null;
}
