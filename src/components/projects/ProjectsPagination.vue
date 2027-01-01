<script setup lang="ts">
import { computed } from "vue";

const props = defineProps<{
  page: number;
  pageSize: number;
  total: number;
}>();

const emit = defineEmits<{
  "update:page": [value: number];
}>();

const totalPages = computed(() => Math.max(1, Math.ceil(props.total / props.pageSize)));
const hasPrevious = computed(() => props.page > 1);
const hasNext = computed(() => props.page < totalPages.value);
const rangeStart = computed(() => (props.total === 0 ? 0 : (props.page - 1) * props.pageSize + 1));
const rangeEnd = computed(() => Math.min(props.page * props.pageSize, props.total));
</script>

<template>
  <nav
    class="flex flex-col gap-4 rounded-lg border border-border bg-surface px-4 py-3 sm:flex-row sm:items-center sm:justify-between"
    aria-label="Projects pagination"
  >
    <p class="text-sm text-text-secondary">
      Showing <span class="font-medium text-text-primary">{{ rangeStart }}</span>
      to <span class="font-medium text-text-primary">{{ rangeEnd }}</span>
      of <span class="font-medium text-text-primary">{{ total }}</span>
    </p>

    <div class="flex items-center gap-2">
      <button
        type="button"
        class="inline-flex h-9 items-center rounded-md border border-border bg-surface px-3 text-sm font-medium text-text-primary transition-colors duration-150 hover:bg-surface-secondary focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary/20 disabled:cursor-not-allowed disabled:opacity-50"
        :disabled="!hasPrevious"
        aria-label="Previous page"
        @click="emit('update:page', page - 1)"
      >
        Previous
      </button>
      <p class="min-w-24 text-center text-sm text-text-secondary">
        Page <span class="font-medium text-text-primary">{{ page }}</span>
        of <span class="font-medium text-text-primary">{{ totalPages }}</span>
      </p>
      <button
        type="button"
        class="inline-flex h-9 items-center rounded-md border border-border bg-surface px-3 text-sm font-medium text-text-primary transition-colors duration-150 hover:bg-surface-secondary focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary/20 disabled:cursor-not-allowed disabled:opacity-50"
        :disabled="!hasNext"
        aria-label="Next page"
        @click="emit('update:page', page + 1)"
      >
        Next
      </button>
    </div>
  </nav>
</template>
