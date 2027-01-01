import { invoke } from "@tauri-apps/api/core";
import type { ProjectListPage, ProjectListQuery } from "../types/projects";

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

export async function getProjectThumbnail(
  thumbnail: string,
): Promise<string | null> {
  return invoke<string | null>("get_project_thumbnail", { thumbnail });
}
