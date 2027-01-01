<script setup lang="ts">
import { useNotifications } from "../../composables/useNotifications";

const { notifications, dismiss } = useNotifications();
</script>

<template>
  <div
    class="pointer-events-none fixed right-4 top-4 z-50 flex w-full max-w-sm flex-col gap-3"
    aria-live="polite"
  >
    <div
      v-for="notification in notifications"
      :key="notification.id"
      :role="notification.kind === 'error' ? 'alert' : 'status'"
      class="pointer-events-auto flex items-start gap-3 rounded-lg border p-4 shadow-sm"
      :class="notification.kind === 'success'
        ? 'border-success/30 bg-surface text-success'
        : notification.kind === 'warning'
          ? 'border-warning/30 bg-surface text-warning'
          : 'border-danger/30 bg-surface text-danger'"
    >
      <p class="min-w-0 flex-1 text-sm leading-6 text-text-primary">{{ notification.message }}</p>
      <button
        type="button"
        class="inline-flex h-6 w-6 shrink-0 items-center justify-center rounded text-text-muted transition-colors duration-150 hover:bg-surface-secondary hover:text-text-primary focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary/20"
        aria-label="Dismiss notification"
        @click="dismiss(notification.id)"
      >
        <svg viewBox="0 0 24 24" class="h-4 w-4" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true">
          <path d="M6 6l12 12M18 6 6 18" stroke-linecap="round" />
        </svg>
      </button>
    </div>
  </div>
</template>
