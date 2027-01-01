<script setup lang="ts">
import { nextTick, onBeforeUnmount, ref, watch } from "vue";

const props = defineProps<{
  projectName: string;
  canReveal: boolean;
}>();

const emit = defineEmits<{
  delete: [];
  reveal: [];
  update: [];
}>();

const open = ref(false);
const rootRef = ref<HTMLElement | null>(null);
const triggerRef = ref<HTMLButtonElement | null>(null);
const revealItemRef = ref<HTMLButtonElement | null>(null);
const updateItemRef = ref<HTMLButtonElement | null>(null);

async function openMenu(): Promise<void> {
  open.value = true;
  await nextTick();
  (props.canReveal ? revealItemRef.value : updateItemRef.value)?.focus();
}

function closeMenu(restoreFocus = false): void {
  open.value = false;
  if (restoreFocus) {
    triggerRef.value?.focus();
  }
}

function toggle(): void {
  if (open.value) {
    closeMenu();
  } else {
    void openMenu();
  }
}

function selectReveal(): void {
  if (!props.canReveal) return;
  closeMenu(true);
  emit("reveal");
}

function selectUpdate(): void {
  closeMenu(true);
  emit("update");
}

function selectDelete(): void {
  closeMenu(true);
  emit("delete");
}

function onDocumentPointerDown(event: MouseEvent | TouchEvent): void {
  const target = event.target;
  if (target instanceof Node && rootRef.value && !rootRef.value.contains(target)) {
    closeMenu();
  }
}

function onRootKeydown(event: KeyboardEvent): void {
  if (event.key === "Escape" && open.value) {
    event.preventDefault();
    closeMenu(true);
  }
}

watch(open, (isOpen) => {
  if (isOpen) {
    document.addEventListener("mousedown", onDocumentPointerDown);
    document.addEventListener("touchstart", onDocumentPointerDown);
  } else {
    document.removeEventListener("mousedown", onDocumentPointerDown);
    document.removeEventListener("touchstart", onDocumentPointerDown);
  }
});

onBeforeUnmount(() => {
  document.removeEventListener("mousedown", onDocumentPointerDown);
  document.removeEventListener("touchstart", onDocumentPointerDown);
});
</script>

<template>
  <div ref="rootRef" class="relative" @keydown="onRootKeydown">
    <button
      ref="triggerRef"
      type="button"
      class="inline-flex h-8 w-8 items-center justify-center rounded-md text-text-secondary transition-colors duration-150 hover:bg-surface-secondary hover:text-text-primary focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary/20"
      :aria-label="`Actions for ${props.projectName}`"
      aria-haspopup="menu"
      :aria-expanded="open"
      @click.stop="toggle"
    >
      <svg viewBox="0 0 24 24" class="h-4 w-4" fill="currentColor" aria-hidden="true">
        <circle cx="5" cy="12" r="1.5" />
        <circle cx="12" cy="12" r="1.5" />
        <circle cx="19" cy="12" r="1.5" />
      </svg>
    </button>

    <div
      v-if="open"
      role="menu"
      class="absolute right-0 z-20 mt-1 w-40 rounded-md border border-border bg-surface p-1 shadow-md"
      @click.stop
    >
      <button
        ref="revealItemRef"
        type="button"
        role="menuitem"
        class="flex w-full items-center rounded px-3 py-2 text-left text-sm font-medium text-text-primary transition-colors duration-150 hover:bg-surface-secondary focus-visible:bg-surface-secondary focus-visible:outline-none disabled:cursor-not-allowed disabled:opacity-50"
        :disabled="!props.canReveal"
        @click="selectReveal"
      >
        Reveal
      </button>
      <button
        ref="updateItemRef"
        type="button"
        role="menuitem"
        class="flex w-full items-center rounded px-3 py-2 text-left text-sm font-medium text-text-primary transition-colors duration-150 hover:bg-surface-secondary focus-visible:bg-surface-secondary focus-visible:outline-none"
        @click="selectUpdate"
      >
        Update
      </button>
      <button
        type="button"
        role="menuitem"
        class="flex w-full items-center rounded px-3 py-2 text-left text-sm font-medium text-danger transition-colors duration-150 hover:bg-danger/10 focus-visible:bg-danger/10 focus-visible:outline-none"
        @click="selectDelete"
      >
        Delete
      </button>
    </div>
  </div>
</template>
