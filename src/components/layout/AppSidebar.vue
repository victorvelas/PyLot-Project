<script setup lang="ts">
import { nextTick, onBeforeUnmount, ref, watch } from "vue";
import { Icon } from "@iconify/vue/offline";
import { useAppShell } from "../../composables/useAppShell";
import AppSidebarNav from "./AppSidebarNav.vue";

const { desktopCollapsed, mobileOpen, toggleDesktopCollapsed, closeMobileNav } = useAppShell();

const drawerRef = ref<HTMLElement | null>(null);
const closeButtonRef = ref<HTMLButtonElement | null>(null);

let previouslyFocused: HTMLElement | null = null;

function focusableElements(): HTMLElement[] {
  if (!drawerRef.value) return [];
  return Array.from(
    drawerRef.value.querySelectorAll<HTMLElement>(
      'button:not([disabled]), [href], input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])',
    ),
  );
}

function onKeydown(event: KeyboardEvent): void {
  if (event.key === "Escape") {
    event.preventDefault();
    closeMobileNav();
    return;
  }

  if (event.key !== "Tab") return;

  const elements = focusableElements();
  if (elements.length === 0) {
    event.preventDefault();
    return;
  }

  const first = elements[0];
  const last = elements[elements.length - 1];
  const active = document.activeElement;

  if (event.shiftKey) {
    if (active === first || !drawerRef.value?.contains(active)) {
      event.preventDefault();
      last.focus();
    }
  } else if (active === last || !drawerRef.value?.contains(active)) {
    event.preventDefault();
    first.focus();
  }
}

watch(mobileOpen, async (isOpen) => {
  if (isOpen) {
    previouslyFocused =
      document.activeElement instanceof HTMLElement ? document.activeElement : null;
    await nextTick();
    closeButtonRef.value?.focus();
    document.addEventListener("keydown", onKeydown);
  } else {
    document.removeEventListener("keydown", onKeydown);
    previouslyFocused?.focus();
    previouslyFocused = null;
  }
});

onBeforeUnmount(() => {
  document.removeEventListener("keydown", onKeydown);
});
</script>

<template>
  <aside
    class="hidden h-full shrink-0 border-r border-border bg-surface transition-[width] duration-200 md:flex md:flex-col"
    :class="desktopCollapsed ? 'w-16' : 'w-60'"
  >
    <AppSidebarNav :collapsed="desktopCollapsed" collapsible @toggle="toggleDesktopCollapsed" />
  </aside>

  <Teleport to="body">
    <div v-if="mobileOpen" class="fixed inset-0 z-40 md:hidden" role="presentation">
      <div
        class="absolute inset-0 bg-[#0F172A]/40"
        aria-hidden="true"
        @click="closeMobileNav"
      ></div>
      <div
        id="app-mobile-navigation"
        ref="drawerRef"
        role="dialog"
        aria-modal="true"
        aria-label="Navigation"
        class="absolute inset-y-0 left-0 flex w-60 max-w-[80vw] flex-col border-r border-border bg-surface shadow-lg"
      >
        <button
          ref="closeButtonRef"
          type="button"
          class="absolute right-2 top-3 inline-flex h-10 w-10 items-center justify-center rounded-md text-text-secondary transition-colors duration-150 hover:bg-surface-secondary hover:text-text-primary focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary/20"
          aria-label="Close navigation menu"
          @click="closeMobileNav"
        >
          <Icon icon="lucide:x" width="20" height="20" aria-hidden="true" />
        </button>
        <AppSidebarNav @navigate="closeMobileNav" />
      </div>
    </div>
  </Teleport>
</template>
