import { computed } from "vue";
import { useRoute, useRouter, type LocationQueryRaw } from "vue-router";
import {
  DEFAULT_PROJECT_LIST_QUERY,
  type PageSize,
  type ProjectListQuery,
  type SortField,
  type SortOrder,
  type ViewMode,
} from "../types/projects";

const ALLOWED_PAGE_SIZES: PageSize[] = [25, 50, 100];
const ALLOWED_VIEWS: ViewMode[] = ["grid", "list"];
const ALLOWED_SORTS: SortField[] = ["newest", "recently_updated", "name"];
const ALLOWED_ORDERS: SortOrder[] = ["asc", "desc"];

function firstValue(value: unknown): string | undefined {
  if (Array.isArray(value)) {
    const first = value[0];
    return typeof first === "string" ? first : undefined;
  }
  return typeof value === "string" ? value : undefined;
}

function parseView(value: unknown): ViewMode {
  const raw = firstValue(value);
  return raw && ALLOWED_VIEWS.includes(raw as ViewMode)
    ? (raw as ViewMode)
    : DEFAULT_PROJECT_LIST_QUERY.view;
}

function parseSort(value: unknown): SortField {
  const raw = firstValue(value);
  return raw && ALLOWED_SORTS.includes(raw as SortField)
    ? (raw as SortField)
    : DEFAULT_PROJECT_LIST_QUERY.sort;
}

function parseOrder(value: unknown): SortOrder {
  const raw = firstValue(value);
  return raw && ALLOWED_ORDERS.includes(raw as SortOrder)
    ? (raw as SortOrder)
    : DEFAULT_PROJECT_LIST_QUERY.order;
}

function parsePageSize(value: unknown): PageSize {
  const raw = firstValue(value);
  const parsed = raw ? Number.parseInt(raw, 10) : NaN;
  return ALLOWED_PAGE_SIZES.includes(parsed as PageSize)
    ? (parsed as PageSize)
    : DEFAULT_PROJECT_LIST_QUERY.pageSize;
}

function parsePage(value: unknown): number {
  const raw = firstValue(value);
  const parsed = raw ? Number.parseInt(raw, 10) : NaN;
  if (!Number.isFinite(parsed) || parsed < 1) {
    return DEFAULT_PROJECT_LIST_QUERY.page;
  }
  return Math.floor(parsed);
}

function parseQuery(raw: Record<string, unknown>): ProjectListQuery {
  return {
    view: parseView(raw.view),
    q: (firstValue(raw.q) ?? DEFAULT_PROJECT_LIST_QUERY.q).trim(),
    page: parsePage(raw.page),
    pageSize: parsePageSize(raw.pageSize),
    sort: parseSort(raw.sort),
    order: parseOrder(raw.order),
  };
}

function toLocationQuery(query: ProjectListQuery): LocationQueryRaw {
  return {
    view: query.view,
    q: query.q || undefined,
    page: String(query.page),
    pageSize: String(query.pageSize),
    sort: query.sort,
    order: query.order,
  };
}

export function useProjectListQuery() {
  const route = useRoute();
  const router = useRouter();

  const query = computed<ProjectListQuery>(() =>
    parseQuery(route.query as Record<string, unknown>),
  );

  async function replaceQuery(patch: Partial<ProjectListQuery>): Promise<void> {
    const next = parseQuery({
      ...toLocationQuery(query.value),
      ...toLocationQuery({ ...query.value, ...patch }),
    });

    // Changing filters/sort/page size should reset page unless page is explicitly set.
    if (
      patch.q !== undefined ||
      patch.pageSize !== undefined ||
      patch.sort !== undefined ||
      patch.order !== undefined
    ) {
      if (patch.page === undefined) {
        next.page = 1;
      }
    }

    const normalized = parseQuery(toLocationQuery(next) as Record<string, unknown>);
    const current = query.value;
    const same =
      normalized.view === current.view &&
      normalized.q === current.q &&
      normalized.page === current.page &&
      normalized.pageSize === current.pageSize &&
      normalized.sort === current.sort &&
      normalized.order === current.order;

    if (same) {
      return;
    }

    await router.replace({ query: toLocationQuery(normalized) });
  }

  async function setPage(page: number): Promise<void> {
    const next = parseQuery({
      ...toLocationQuery(query.value),
      page: String(page),
    });
    await router.replace({ query: toLocationQuery(next) });
  }

  return {
    query,
    replaceQuery,
    setPage,
  };
}
