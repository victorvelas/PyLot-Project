<script setup lang="ts">
import { onBeforeUnmount, onMounted } from "vue";
import { RouterView } from "vue-router";
import { Icon } from "@iconify/vue/offline";
import AppSidebar from "./AppSidebar.vue";
import { provideAppShell } from "../../composables/useAppShell";

const { mobileOpen, openMobileNav } = provideAppShell();

const desktopQuery = window.matchMedia("(min-width: 768px)");

function onBreakpointChange(event: MediaQueryListEvent): void {
  if (event.matches) {
    mobileOpen.value = false;
  }
}

onMounted(() => {
  desktopQuery.addEventListener("change", onBreakpointChange);
});

onBeforeUnmount(() => {
  desktopQuery.removeEventListener("change", onBreakpointChange);
});
</script>

<template>
  <div class="flex h-screen overflow-hidden bg-bg">
    <AppSidebar />
    <div class="flex min-w-0 flex-1 flex-col">
      <header class="flex h-14 shrink-0 items-center gap-3 border-b border-border bg-surface px-4 md:hidden">
        <button
          type="button"
          class="inline-flex h-10 w-10 shrink-0 items-center justify-center rounded-md border border-border bg-surface text-text-primary transition-colors duration-150 hover:bg-surface-secondary focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary/20"
          aria-label="Open navigation menu"
          :aria-expanded="mobileOpen"
          aria-controls="app-mobile-navigation"
          @click="openMobileNav"
        >
          <Icon icon="lucide:menu" width="20" height="20" aria-hidden="true" />
        </button>
        <span class="text-base font-semibold tracking-tight text-text-primary">PyLot</span>
      </header>
      <div
        class="min-h-0 flex-1"
        :class="mobileOpen ? 'overflow-hidden' : 'overflow-y-auto'"
      >
        <RouterView />
      </div>
    </div>
  </div>
</template>
