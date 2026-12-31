export type ViewMode = "grid" | "list";
export type SortField = "newest" | "recently_updated" | "name";
export type SortOrder = "asc" | "desc";
export type PageSize = 25 | 50 | 100;

export interface Project {
  id: string;
  name: string;
  description: string;
  thumbnail: string | null;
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
