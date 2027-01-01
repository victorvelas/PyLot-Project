<script setup lang="ts">
withDefaults(
  defineProps<{
    title: string;
    eyebrow?: string;
    description?: string | null;
  }>(),
  {
    eyebrow: "PyLot",
    description: null,
  },
);
</script>

<template>
  <div class="flex min-h-screen flex-col bg-bg px-4 py-6 sm:px-6 lg:px-8">
    <div class="mx-auto flex w-full max-w-7xl flex-1 flex-col gap-6">
      <header class="border-b border-border pb-6">
        <div class="flex flex-col gap-4 sm:flex-row sm:items-start sm:justify-between">
          <div class="min-w-0 max-w-2xl">
            <p class="text-sm font-medium tracking-wide text-text-secondary">{{ eyebrow }}</p>
            <h1 class="mt-2 text-3xl font-semibold tracking-tight text-text-primary">{{ title }}</h1>
            <p v-if="description" class="mt-3 text-sm leading-6 text-text-secondary">
              {{ description }}
            </p>
          </div>
          <div
            v-if="$slots['header-actions']"
            class="flex shrink-0 flex-wrap items-center gap-3 sm:justify-end"
          >
            <slot name="header-actions" />
          </div>
        </div>
      </header>

      <main class="flex flex-1 flex-col gap-6">
        <slot />
      </main>

      <footer class="mt-auto border-t border-border pt-6">
        <div class="flex flex-col gap-1 text-xs text-text-muted sm:flex-row sm:items-center sm:justify-between">
          <p>PyLot</p>
          <p>Local project workspace</p>
        </div>
      </footer>
    </div>
  </div>
</template>
