<script setup lang="ts">
import { useId } from "vue";

const props = withDefaults(
  defineProps<{
    previewUrl: string | null;
    selectedFileName: string | null;
    loading?: boolean;
    error?: string;
    disabled?: boolean;
    buttonId?: string;
  }>(),
  {
    loading: false,
    error: undefined,
    disabled: false,
    buttonId: undefined,
  },
);

const emit = defineEmits<{
  pick: [];
}>();

const labelId = useId();
const errorId = useId();
</script>

<template>
  <div class="flex flex-col gap-4 sm:flex-row sm:items-start">
    <div
      class="flex aspect-[16/10] w-full max-w-[180px] shrink-0 items-center justify-center overflow-hidden rounded-md border border-border bg-surface-secondary text-text-secondary"
      :aria-busy="props.loading"
    >
      <img
        v-if="props.previewUrl"
        :src="props.previewUrl"
        alt="Project thumbnail preview"
        class="h-full w-full object-cover"
      />
      <span v-else class="px-3 text-center text-xs text-text-muted">
        {{ props.loading ? "Loading preview..." : "No thumbnail selected" }}
      </span>
    </div>

    <div class="min-w-0 flex-1">
      <p :id="labelId" class="text-sm font-medium text-text-primary">Thumbnail</p>
      <p class="mt-1 text-xs leading-5 text-text-secondary">
        PNG, JPG, JPEG, or GIF up to 100 MB. The image is copied when the project is saved.
      </p>
      <div class="mt-3 flex flex-wrap items-center gap-3">
        <button
          :id="props.buttonId"
          type="button"
          class="inline-flex h-10 items-center justify-center rounded-md border border-border bg-surface px-4 text-sm font-medium text-text-primary transition-colors duration-150 hover:bg-surface-secondary focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary/20 disabled:cursor-not-allowed disabled:opacity-60"
          :disabled="props.loading || props.disabled"
          :aria-labelledby="labelId"
          :aria-describedby="props.error ? errorId : undefined"
          @click="emit('pick')"
        >
          {{ props.loading ? "Loading..." : props.previewUrl ? "Change image" : "Choose image" }}
        </button>
        <span v-if="props.selectedFileName" class="min-w-0 max-w-full truncate text-xs text-text-muted" :title="props.selectedFileName">
          {{ props.selectedFileName }}
        </span>
      </div>
      <p v-if="props.error" :id="errorId" class="mt-2 text-xs font-medium text-danger">
        {{ props.error }}
      </p>
    </div>
  </div>
</template>
