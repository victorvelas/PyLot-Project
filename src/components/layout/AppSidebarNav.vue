<script setup lang="ts">
import { computed } from "vue";
import { RouterLink, useRoute, useRouter } from "vue-router";
import { Icon } from "@iconify/vue/offline";
import { getNavigationItems, type NavigationItem } from "../../router/navigation";

const props = withDefaults(
  defineProps<{
    collapsed?: boolean;
    collapsible?: boolean;
  }>(),
  {
    collapsed: false,
    collapsible: false,
  },
);

const emit = defineEmits<{
  toggle: [];
  navigate: [];
}>();

const route = useRoute();
const router = useRouter();

const navItems = computed(() => getNavigationItems(router.getRoutes()));

const activeNavName = computed(() => {
  const group = route.meta.activeNav;
  return typeof group === "string" ? group : String(route.name ?? "");
});

function isActive(item: NavigationItem): boolean {
  return item.name === activeNavName.value;
}

const toggleLabel = computed(() => (props.collapsed ? "Expand sidebar" : "Collapse sidebar"));
</script>

<template>
  <div class="flex h-full min-h-0 flex-col">
    <div
      class="flex h-16 shrink-0 items-center border-b border-border"
      :class="collapsed ? 'justify-center px-2' : 'px-5'"
    >
      <RouterLink
        to="/"
        class="inline-flex items-center rounded-md focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary/20"
        :aria-label="collapsed ? 'PyLot home' : undefined"
        @click="emit('navigate')"
      >
        <span
          v-if="collapsed"
          class="inline-flex h-8 w-8 items-center justify-center rounded-md bg-surface-secondary text-base font-semibold text-text-primary"
          aria-hidden="true"
        >
          P
        </span>
        <span v-else class="text-base font-semibold tracking-tight text-text-primary">PyLot</span>
      </RouterLink>
    </div>

    <nav class="flex-1 space-y-1 overflow-y-auto p-2" aria-label="Main navigation">
      <RouterLink
        v-for="item in navItems"
        :key="item.name"
        :to="item.to"
        :title="collapsed ? item.label : undefined"
        :aria-label="collapsed ? item.label : undefined"
        :aria-current="isActive(item) ? 'page' : undefined"
        class="group relative flex h-10 items-center gap-3 rounded-md px-3 text-sm font-medium transition-colors duration-150 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary/20"
        :class="[
          collapsed ? 'justify-center px-0' : '',
          isActive(item)
            ? 'bg-surface-secondary text-text-primary'
            : 'text-text-secondary hover:bg-surface-secondary hover:text-text-primary',
        ]"
        @click="emit('navigate')"
      >
        <span
          v-if="isActive(item)"
          class="absolute inset-y-2 left-0 w-0.5 rounded-full bg-primary"
          aria-hidden="true"
        ></span>
        <Icon
          :icon="item.icon"
          width="20"
          height="20"
          aria-hidden="true"
          class="h-5 w-5 shrink-0"
        />
        <span v-if="!collapsed" class="truncate">{{ item.label }}</span>
      </RouterLink>
    </nav>

    <div v-if="collapsible" class="shrink-0 border-t border-border p-2">
      <button
        type="button"
        class="flex h-10 w-full items-center gap-3 rounded-md px-3 text-sm font-medium text-text-secondary transition-colors duration-150 hover:bg-surface-secondary hover:text-text-primary focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary/20"
        :class="collapsed ? 'justify-center px-0' : ''"
        :title="toggleLabel"
        :aria-label="toggleLabel"
        :aria-expanded="!collapsed"
        @click="emit('toggle')"
      >
        <Icon
          :icon="collapsed ? 'lucide:panel-left-open' : 'lucide:panel-left-close'"
          width="20"
          height="20"
          aria-hidden="true"
          class="h-5 w-5 shrink-0"
        />
        <span v-if="!collapsed" class="truncate">{{ toggleLabel }}</span>
      </button>
    </div>
  </div>
</template>
