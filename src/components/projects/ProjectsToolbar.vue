<script setup lang="ts">
import type { PageSize, SortField, SortOrder, ViewMode } from "../../types/projects";

defineProps<{
  searchInput: string;
  viewMode: ViewMode;
  sort: SortField;
  order: SortOrder;
  pageSize: PageSize;
  total: number;
}>();

const emit = defineEmits<{
  "update:searchInput": [value: string];
  "update:viewMode": [value: ViewMode];
  "update:sort": [value: SortField];
  "update:order": [value: SortOrder];
  "update:pageSize": [value: PageSize];
}>();

function onSearchInput(event: Event): void {
  emit("update:searchInput", (event.target as HTMLInputElement).value);
}

function onSortChange(event: Event): void {
  emit("update:sort", (event.target as HTMLSelectElement).value as SortField);
}

function onOrderChange(event: Event): void {
  emit("update:order", (event.target as HTMLSelectElement).value as SortOrder);
}

function onPageSizeChange(event: Event): void {
  const value = Number.parseInt((event.target as HTMLSelectElement).value, 10);
  if (value === 25 || value === 50 || value === 100) {
    emit("update:pageSize", value);
  }
}
</script>

<template>
  <section class="rounded-lg border border-border bg-surface p-4">
    <div class="flex flex-col gap-4 xl:flex-row xl:items-end xl:justify-between">
      <div class="flex-1">
        <label for="project-search" class="block text-sm font-medium text-text-primary">
          Search projects
        </label>
        <div class="relative mt-2">
          <div class="pointer-events-none absolute inset-y-0 left-0 flex items-center pl-3 text-text-muted">
            <svg viewBox="0 0 24 24" class="h-4 w-4" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true">
              <circle cx="11" cy="11" r="6.5" />
              <path d="m16 16 4.2 4.2" stroke-linecap="round" />
            </svg>
          </div>
          <input
            id="project-search"
            :value="searchInput"
            type="search"
            name="q"
            autocomplete="off"
            placeholder="Search by project name"
            class="h-10 w-full rounded-md border border-border bg-bg py-2 pr-3 pl-10 text-sm text-text-primary placeholder:text-text-muted transition-colors duration-150 outline-none focus:border-primary focus:ring-2 focus:ring-primary/15"
            @input="onSearchInput"
          />
        </div>
      </div>

      <div class="flex flex-col gap-3 sm:flex-row sm:flex-wrap sm:items-end">
        <div>
          <span class="block text-sm font-medium text-text-primary">View</span>
          <div class="mt-2 inline-flex rounded-md border border-border bg-surface-secondary p-1">
            <button
              type="button"
              class="inline-flex h-8 items-center gap-2 rounded px-3 text-sm font-medium transition-colors duration-150 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary/20"
              :class="viewMode === 'grid' ? 'bg-surface text-text-primary shadow-sm' : 'text-text-secondary hover:text-text-primary'"
              :aria-pressed="viewMode === 'grid'"
              aria-label="Grid view"
              @click="emit('update:viewMode', 'grid')"
            >
              <svg viewBox="0 0 24 24" class="h-4 w-4" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true">
                <path d="M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z" />
              </svg>
              Grid
            </button>
            <button
              type="button"
              class="inline-flex h-8 items-center gap-2 rounded px-3 text-sm font-medium transition-colors duration-150 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary/20"
              :class="viewMode === 'list' ? 'bg-surface text-text-primary shadow-sm' : 'text-text-secondary hover:text-text-primary'"
              :aria-pressed="viewMode === 'list'"
              aria-label="List view"
              @click="emit('update:viewMode', 'list')"
            >
              <svg viewBox="0 0 24 24" class="h-4 w-4" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true">
                <path d="M4 7h16M4 12h16M4 17h16" stroke-linecap="round" />
              </svg>
              List
            </button>
          </div>
        </div>

        <div class="min-w-44">
          <label for="project-sort" class="block text-sm font-medium text-text-primary">Sort by</label>
          <select
            id="project-sort"
            :value="sort"
            class="mt-2 h-10 w-full rounded-md border border-border bg-bg px-3 text-sm text-text-primary transition-colors duration-150 outline-none focus:border-primary focus:ring-2 focus:ring-primary/15"
            @change="onSortChange"
          >
            <option value="newest">Newest</option>
            <option value="recently_updated">Recently updated</option>
            <option value="name">Project name</option>
          </select>
        </div>

        <div class="min-w-36">
          <label for="project-order" class="block text-sm font-medium text-text-primary">Order</label>
          <select
            id="project-order"
            :value="order"
            class="mt-2 h-10 w-full rounded-md border border-border bg-bg px-3 text-sm text-text-primary transition-colors duration-150 outline-none focus:border-primary focus:ring-2 focus:ring-primary/15"
            @change="onOrderChange"
          >
            <option value="desc">Descending</option>
            <option value="asc">Ascending</option>
          </select>
        </div>

        <div class="min-w-28">
          <label for="project-page-size" class="block text-sm font-medium text-text-primary">Per page</label>
          <select
            id="project-page-size"
            :value="pageSize"
            class="mt-2 h-10 w-full rounded-md border border-border bg-bg px-3 text-sm text-text-primary transition-colors duration-150 outline-none focus:border-primary focus:ring-2 focus:ring-primary/15"
            @change="onPageSizeChange"
          >
            <option :value="25">25</option>
            <option :value="50">50</option>
            <option :value="100">100</option>
          </select>
        </div>
      </div>
    </div>

    <p class="mt-4 text-sm text-text-secondary">
      {{ total }} {{ total === 1 ? "project" : "projects" }}
    </p>
  </section>
</template>
