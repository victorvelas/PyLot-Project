<script setup lang="ts">
import { computed } from "vue";
import { RouterLink } from "vue-router";
import type { Project, ViewMode } from "../../types/projects";
import ProjectActionsMenu from "./ProjectActionsMenu.vue";

const props = defineProps<{
  project: Project;
  viewMode: ViewMode;
  thumbnailUrl: string | null;
  thumbnailLoading: boolean;
}>();

const emit = defineEmits<{
  delete: [project: Project];
}>();

const editPath = computed(() => `/projects/${props.project.id}`);

const initials = computed(() => {
  const parts = props.project.name.trim().split(/\s+/).filter(Boolean);
  if (parts.length === 0) return "P";
  return parts
    .slice(0, 2)
    .map((part) => part[0]?.toUpperCase() ?? "")
    .join("");
});

const updatedLabel = computed(() => {
  const date = new Date(props.project.updated_at);
  if (Number.isNaN(date.getTime())) {
    return "Unknown update date";
  }
  return new Intl.DateTimeFormat(undefined, {
    year: "numeric",
    month: "short",
    day: "numeric",
  }).format(date);
});
</script>

<template>
  <article
    class="group rounded-lg border border-border bg-surface transition-colors duration-150 hover:border-[#CBD5E1]"
    :class="viewMode === 'list' ? 'flex items-start gap-4 p-4' : 'flex h-full flex-col overflow-hidden'"
  >
    <RouterLink
      :to="editPath"
      class="relative flex shrink-0 items-center justify-center overflow-hidden bg-surface-secondary text-text-secondary focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-primary/30"
      :class="viewMode === 'list' ? 'h-20 w-20 rounded-md border border-border' : 'aspect-[16/10] w-full border-b border-border'"
      :aria-label="`Edit ${project.name}`"
    >
      <img
        v-if="thumbnailUrl"
        :src="thumbnailUrl"
        :alt="`${project.name} thumbnail`"
        class="h-full w-full object-cover"
        loading="lazy"
      />
      <div
        v-else
        class="flex h-full w-full flex-col items-center justify-center gap-2 px-3 text-center"
      >
        <div class="flex h-10 w-10 items-center justify-center rounded-md border border-border bg-surface text-sm font-semibold text-primary">
          <span>{{ initials }}</span>
        </div>
        <span class="text-xs text-text-muted">
          {{ thumbnailLoading ? "Loading thumbnail..." : "No thumbnail" }}
        </span>
      </div>
    </RouterLink>

    <div class="flex min-w-0 flex-1 flex-col" :class="viewMode === 'list' ? 'py-1' : 'p-4'">
      <div class="flex items-start justify-between gap-3">
        <h2 class="min-w-0 truncate text-base font-semibold text-text-primary" :title="project.name">
          <RouterLink
            :to="editPath"
            class="rounded-sm transition-colors duration-150 hover:text-primary focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary/20"
          >
            {{ project.name }}
          </RouterLink>
        </h2>
        <div class="flex shrink-0 items-center gap-2">
          <span
            v-if="viewMode === 'list'"
            class="text-xs text-text-muted"
          >
            Updated {{ updatedLabel }}
          </span>
          <ProjectActionsMenu
            :project-name="project.name"
            @delete="emit('delete', project)"
          />
        </div>
      </div>

      <p
        class="mt-2 text-sm leading-6 text-text-secondary"
        :class="viewMode === 'list' ? 'line-clamp-2' : 'line-clamp-3'"
        :title="project.description"
      >
        {{ project.description || "No description provided." }}
      </p>

      <div v-if="viewMode === 'grid'" class="mt-4 flex items-center justify-between gap-3 text-xs text-text-muted">
        <span class="truncate">Updated {{ updatedLabel }}</span>
        <span class="shrink-0 rounded border border-border bg-surface-secondary px-2 py-1 font-medium text-text-secondary">
          Project
        </span>
      </div>
    </div>
  </article>
</template>
