<script setup lang="ts">
import { useId } from "vue";

const props = withDefaults(
  defineProps<{
    repositoryUrl: string;
    repositoryUrlError?: string;
    pushOnSave: boolean;
    disabled?: boolean;
    showPushOnSave: boolean;
    showRemoveGit: boolean;
    urlInputId: string;
    gitInitialized?: boolean;
    removingGit?: boolean;
  }>(),
  {
    repositoryUrlError: undefined,
    disabled: false,
    gitInitialized: false,
    removingGit: false,
  },
);

const emit = defineEmits<{
  "update:repositoryUrl": [value: string];
  "update:pushOnSave": [value: boolean];
  removeGit: [];
}>();

const urlErrorId = useId();
const helperId = useId();
</script>

<template>
  <section class="rounded-lg border border-border bg-surface p-6">
    <div>
      <h2 class="text-base font-semibold text-text-primary">Git</h2>
      <p class="mt-1 text-sm leading-6 text-text-secondary">
        {{ props.gitInitialized
          ? "Git is initialized for this project. Remove Git to change these settings."
          : "Connect this project to a remote Git repository. An initial commit and README are created on save." }}
      </p>
    </div>

    <div class="mt-5 grid grid-cols-1 gap-4 md:grid-cols-2">
      <div>
        <label :for="props.urlInputId" class="text-sm font-medium text-text-primary">
          Repository URL <span class="text-danger" aria-hidden="true">*</span>
        </label>
        <input
          :id="props.urlInputId"
          type="url"
          class="mt-2 flex h-10 w-full rounded-md border bg-surface px-3 text-sm text-text-primary placeholder:text-text-muted transition-colors duration-150 focus-visible:outline-none focus-visible:ring-2 disabled:cursor-not-allowed disabled:bg-surface-secondary disabled:text-text-muted"
          :class="props.repositoryUrlError
            ? 'border-danger focus-visible:ring-danger/20'
            : 'border-border focus-visible:ring-primary/20'"
          :value="props.repositoryUrl"
          placeholder="https://github.com/username/repository.git"
          :disabled="props.disabled"
          required
          :aria-invalid="Boolean(props.repositoryUrlError)"
          :aria-describedby="props.repositoryUrlError ? urlErrorId : helperId"
          @input="emit('update:repositoryUrl', ($event.target as HTMLInputElement).value)"
        />
        <p v-if="props.repositoryUrlError" :id="urlErrorId" class="mt-1.5 text-xs font-medium text-danger">
          {{ props.repositoryUrlError }}
        </p>
        <p v-else :id="helperId" class="mt-1.5 text-xs leading-5 text-text-muted">
          The remote repository used for the initial push.
        </p>
      </div>

      <label
        v-if="props.showPushOnSave"
        class="inline-flex items-start gap-2 text-sm text-text-primary"
        :class="props.disabled ? 'cursor-not-allowed opacity-60' : 'cursor-pointer'"
      >
        <input
          type="checkbox"
          class="mt-0.5 h-4 w-4 rounded border-border accent-primary focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary/20"
          :checked="props.pushOnSave"
          :disabled="props.disabled"
          @change="emit('update:pushOnSave', ($event.target as HTMLInputElement).checked)"
        />
        <span>Push on save</span>
      </label>

      <div v-if="props.showRemoveGit" class="border-t border-border pt-4 md:col-span-2">
        <button
          type="button"
          class="inline-flex h-10 items-center justify-center rounded-md bg-danger px-4 text-sm font-medium text-white transition-colors duration-150 hover:bg-danger/90 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-danger/20 disabled:cursor-not-allowed disabled:opacity-60"
          :disabled="props.removingGit"
          @click="emit('removeGit')"
        >
          {{ props.removingGit ? "Removing..." : "Remove git" }}
        </button>
      </div>
    </div>
  </section>
</template>
