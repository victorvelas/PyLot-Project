<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from "vue";
import { RouterLink } from "vue-router";
import ConfirmDialog from "../components/ui/ConfirmDialog.vue";
import ProjectCard from "../components/projects/ProjectCard.vue";
import ProjectsPagination from "../components/projects/ProjectsPagination.vue";
import ProjectsToolbar from "../components/projects/ProjectsToolbar.vue";
import { useNotifications } from "../composables/useNotifications";
import { useProjectListQuery } from "../composables/useProjectListQuery";
import {
  deleteProject,
  getProjectThumbnail,
  listProjects,
} from "../services/projects";
import type { PageSize, Project, SortField, SortOrder, ViewMode } from "../types/projects";
import { getErrorMessage as getReadableError } from "../utils/projectForm";

const { query, replaceQuery, setPage } = useProjectListQuery();
const { notifySuccess, notifyWarning, notifyError } = useNotifications();

const projects = ref<Project[]>([]);
const total = ref(0);
const loading = ref(false);
const errorMessage = ref<string | null>(null);
const hasLoadedOnce = ref(false);
const searchInput = ref(query.value.q);

const thumbnailUrls = ref<Record<string, string | null>>({});
const thumbnailLoading = ref<Record<string, boolean>>({});
const pendingDelete = ref<Project | null>(null);
const deleteDialogOpen = ref(false);
const deleting = ref(false);
let activeRequestId = 0;
let searchDebounceHandle: number | undefined;

const hasSearch = computed(() => query.value.q.trim().length > 0);
const showEmptyLibrary = computed(
  () => !loading.value && !errorMessage.value && hasLoadedOnce.value && total.value === 0 && !hasSearch.value,
);
const showEmptySearch = computed(
  () => !loading.value && !errorMessage.value && hasLoadedOnce.value && total.value === 0 && hasSearch.value,
);
const showList = computed(() => !loading.value && !errorMessage.value && projects.value.length > 0);

const resultLabel = computed(() => {
  if (loading.value) return "Loading projects...";
  if (errorMessage.value) return "Could not load projects.";
  return `${total.value} ${total.value === 1 ? "project" : "projects"}`;
});

function clearSearchDebounce(): void {
  if (searchDebounceHandle !== undefined) {
    window.clearTimeout(searchDebounceHandle);
    searchDebounceHandle = undefined;
  }
}

function getErrorMessage(error: unknown): string {
  if (typeof error === "string" && error.trim()) return error;
  if (error instanceof Error && error.message.trim()) return error.message;
  return "An unexpected error occurred while loading projects.";
}

async function loadThumbnails(items: Project[], requestId: number): Promise<void> {
  const entries = await Promise.all(
    items.map(async (project) => {
      const path = project.thumbnail?.trim();
      if (!path) {
        return [project.id, null] as const;
      }

      thumbnailLoading.value = { ...thumbnailLoading.value, [project.id]: true };
      try {
        const dataUrl = await getProjectThumbnail(path);
        return [project.id, dataUrl] as const;
      } catch {
        // Missing/invalid thumbnails fall back to placeholder without failing the page.
        return [project.id, null] as const;
      } finally {
        if (requestId === activeRequestId) {
          const nextLoading = { ...thumbnailLoading.value };
          delete nextLoading[project.id];
          thumbnailLoading.value = nextLoading;
        }
      }
    }),
  );

  if (requestId !== activeRequestId) {
    return;
  }

  const nextUrls: Record<string, string | null> = {};
  for (const [projectId, url] of entries) {
    nextUrls[projectId] = url;
  }
  thumbnailUrls.value = nextUrls;
}

async function loadProjects(): Promise<void> {
  const requestId = ++activeRequestId;
  loading.value = true;
  errorMessage.value = null;

  try {
    const page = await listProjects(query.value);
    if (requestId !== activeRequestId) {
      return;
    }

    projects.value = page.items;
    total.value = page.total;
    hasLoadedOnce.value = true;

    // Keep URL in sync when backend clamps page (e.g. page out of range).
    if (page.page !== query.value.page || page.page_size !== query.value.pageSize) {
      await setPage(page.page);
    }

    void loadThumbnails(page.items, requestId);
  } catch (error) {
    if (requestId !== activeRequestId) {
      return;
    }
    projects.value = [];
    total.value = 0;
    thumbnailUrls.value = {};
    thumbnailLoading.value = {};
    errorMessage.value = getErrorMessage(error);
    hasLoadedOnce.value = true;
  } finally {
    if (requestId === activeRequestId) {
      loading.value = false;
    }
  }
}

watch(
  () => query.value.q,
  (value) => {
    if (searchInput.value !== value) {
      searchInput.value = value;
    }
  },
);

let lastLoadedKey = "";

watch(
  () => ({ ...query.value }),
  async (value) => {
    const key = JSON.stringify(value);
    if (key === lastLoadedKey) {
      return;
    }
    lastLoadedKey = key;
    await loadProjects();
  },
  { immediate: true, deep: true },
);

watch(searchInput, (value) => {
  clearSearchDebounce();
  const trimmed = value.trim();
  if (trimmed === query.value.q) {
    return;
  }

  searchDebounceHandle = window.setTimeout(() => {
    void replaceQuery({ q: trimmed, page: 1 });
  }, 200);
});

onBeforeUnmount(() => {
  clearSearchDebounce();
  activeRequestId += 1;
});

function onViewModeChange(value: ViewMode): void {
  void replaceQuery({ view: value });
}

function onSortChange(value: SortField): void {
  void replaceQuery({ sort: value, page: 1 });
}

function onOrderChange(value: SortOrder): void {
  void replaceQuery({ order: value, page: 1 });
}

function onPageSizeChange(value: PageSize): void {
  void replaceQuery({ pageSize: value, page: 1 });
}

function onPageChange(value: number): void {
  void setPage(value);
}

function retry(): void {
  void loadProjects();
}

function requestDelete(project: Project): void {
  if (deleting.value) return;
  pendingDelete.value = project;
  deleteDialogOpen.value = true;
}

function cancelDelete(): void {
  if (deleting.value) return;
  deleteDialogOpen.value = false;
  pendingDelete.value = null;
}

async function confirmDelete(): Promise<void> {
  const project = pendingDelete.value;
  if (!project || deleting.value) return;
  deleting.value = true;
  try {
    const result = await deleteProject(project.id);
    deleteDialogOpen.value = false;
    pendingDelete.value = null;
    notifySuccess("Project deleted successfully.");
    if (result.warning) {
      notifyWarning(result.warning);
    }
    await loadProjects();
  } catch (error) {
    deleteDialogOpen.value = false;
    pendingDelete.value = null;
    notifyError(getReadableError(error, "Could not delete the project."));
  } finally {
    deleting.value = false;
  }
}
</script>

<template>
  <main class="min-h-screen bg-bg px-4 py-6 sm:px-6 lg:px-8">
    <div class="mx-auto flex w-full max-w-7xl flex-col gap-6">
      <header class="flex flex-col gap-3 border-b border-border pb-6 sm:flex-row sm:items-end sm:justify-between">
        <div class="max-w-2xl">
          <p class="text-sm font-medium tracking-wide text-text-secondary">PyLot</p>
          <h1 class="mt-2 text-3xl font-semibold tracking-tight text-text-primary">Projects</h1>
          <p class="mt-3 text-sm leading-6 text-text-secondary">
            Browse and manage the projects stored in your local PyLot workspace.
          </p>
        </div>
        <div class="flex flex-col items-start gap-3 sm:items-end">
          <p class="text-sm text-text-muted" aria-live="polite">{{ resultLabel }}</p>
          <RouterLink
            to="/projects/new"
            class="inline-flex h-10 items-center justify-center gap-2 rounded-md bg-primary px-4 text-sm font-medium text-primary-foreground transition-colors duration-150 hover:bg-primary-hover focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary/20"
          >
            <svg viewBox="0 0 24 24" class="h-4 w-4" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true">
              <path d="M12 5v14M5 12h14" stroke-linecap="round" />
            </svg>
            New project
          </RouterLink>
        </div>
      </header>

      <ProjectsToolbar
        :search-input="searchInput"
        :view-mode="query.view"
        :sort="query.sort"
        :order="query.order"
        :page-size="query.pageSize"
        :total="total"
        @update:search-input="searchInput = $event"
        @update:view-mode="onViewModeChange"
        @update:sort="onSortChange"
        @update:order="onOrderChange"
        @update:page-size="onPageSizeChange"
      />

      <section
        v-if="loading"
        class="rounded-lg border border-border bg-surface px-6 py-16 text-center"
        aria-live="polite"
      >
        <div class="mx-auto flex max-w-sm flex-col items-center gap-4">
          <div class="h-10 w-10 animate-spin rounded-full border-2 border-border border-t-primary" aria-hidden="true"></div>
          <div>
            <h2 class="text-base font-semibold text-text-primary">Loading projects</h2>
            <p class="mt-2 text-sm leading-6 text-text-secondary">
              Fetching your project list from local storage.
            </p>
          </div>
        </div>
      </section>

      <section
        v-else-if="errorMessage"
        class="rounded-lg border border-[#FECACA] bg-[#FEF2F2] px-6 py-8"
        role="alert"
      >
        <div class="flex flex-col gap-4 sm:flex-row sm:items-start sm:justify-between">
          <div>
            <h2 class="text-base font-semibold text-[#991B1B]">Could not load projects</h2>
            <p class="mt-2 text-sm leading-6 text-[#B91C1C]">{{ errorMessage }}</p>
          </div>
          <button
            type="button"
            class="inline-flex h-10 items-center justify-center rounded-md border border-[#FCA5A5] bg-white px-4 text-sm font-medium text-[#991B1B] transition-colors duration-150 hover:bg-[#FEF2F2] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-danger/20"
            @click="retry"
          >
            Retry
          </button>
        </div>
      </section>

      <section
        v-else-if="showEmptyLibrary"
        class="rounded-lg border border-dashed border-border bg-surface px-6 py-16 text-center"
      >
        <div class="mx-auto max-w-md">
          <div class="mx-auto flex h-12 w-12 items-center justify-center rounded-lg border border-border bg-surface-secondary text-text-secondary">
            <svg viewBox="0 0 24 24" class="h-5 w-5" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true">
              <path d="M3 7.5A1.5 1.5 0 0 1 4.5 6h5l1.5 1.5H19.5A1.5 1.5 0 0 1 21 9v7.5a1.5 1.5 0 0 1-1.5 1.5h-15A1.5 1.5 0 0 1 3 16.5z" />
            </svg>
          </div>
          <h2 class="mt-4 text-base font-semibold text-text-primary">No projects yet</h2>
          <p class="mt-2 text-sm leading-6 text-text-secondary">
            Your PyLot projects will appear here once they are available in local storage.
          </p>
        </div>
      </section>

      <section
        v-else-if="showEmptySearch"
        class="rounded-lg border border-dashed border-border bg-surface px-6 py-16 text-center"
      >
        <div class="mx-auto max-w-md">
          <div class="mx-auto flex h-12 w-12 items-center justify-center rounded-lg border border-border bg-surface-secondary text-text-secondary">
            <svg viewBox="0 0 24 24" class="h-5 w-5" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true">
              <circle cx="11" cy="11" r="6.5" />
              <path d="m16 16 4.2 4.2" stroke-linecap="round" />
            </svg>
          </div>
          <h2 class="mt-4 text-base font-semibold text-text-primary">No matching projects</h2>
          <p class="mt-2 text-sm leading-6 text-text-secondary">
            No projects match "<span class="font-medium text-text-primary">{{ query.q }}</span>". Try a different name.
          </p>
          <button
            type="button"
            class="mt-5 inline-flex h-10 items-center justify-center rounded-md border border-border bg-surface px-4 text-sm font-medium text-text-primary transition-colors duration-150 hover:bg-surface-secondary focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary/20"
            @click="searchInput = ''; replaceQuery({ q: '', page: 1 })"
          >
            Clear search
          </button>
        </div>
      </section>

      <section v-else-if="showList" aria-label="Projects list">
        <div
          :class="query.view === 'grid'
            ? 'grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-3 2xl:grid-cols-4'
            : 'flex flex-col gap-3'"
        >
          <ProjectCard
            v-for="project in projects"
            :key="project.id"
            :project="project"
            :view-mode="query.view"
            :thumbnail-url="thumbnailUrls[project.id] ?? null"
            :thumbnail-loading="Boolean(thumbnailLoading[project.id])"
            @delete="requestDelete"
          />
        </div>
      </section>

      <ProjectsPagination
        v-if="!errorMessage && total > 0"
        :page="query.page"
        :page-size="query.pageSize"
        :total="total"
        @update:page="onPageChange"
      />
    </div>

    <ConfirmDialog
      :open="deleteDialogOpen"
      title="Delete project?"
      message="Are you sure you want to delete this project?"
      confirm-label="Delete"
      tone="danger"
      :busy="deleting"
      @confirm="confirmDelete"
      @cancel="cancelDelete"
    />
  </main>
</template>
