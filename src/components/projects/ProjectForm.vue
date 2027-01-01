<script setup lang="ts">
import { computed, nextTick, ref, useId } from "vue";
import { useForm } from "@tanstack/vue-form";
import { RouterLink } from "vue-router";
import GitSettingsCard from "./GitSettingsCard.vue";
import ThumbnailPicker from "./ThumbnailPicker.vue";
import {
  deriveAlias,
  getErrorMessage,
  mapBackendError,
  MAX_DESCRIPTION_LENGTH,
  validateAlias,
  validateDescription,
  validateGitRepositoryUrl,
  validateName,
  validateProjectType,
} from "../../utils/projectForm";
import {
  PROJECT_TYPE_OPTIONS,
  type ProjectFormValues,
  type ProjectType,
} from "../../types/projects";
import {
  pickThumbnailFile,
  previewProjectThumbnail,
} from "../../services/projects";

const props = withDefaults(
  defineProps<{
    mode: "create" | "edit";
    initialValues: ProjectFormValues;
    initialThumbnailUrl?: string | null;
    gitAvailable: boolean | null;
    gitInitialized?: boolean;
    submitting?: boolean;
    formError?: string | null;
    removingGit?: boolean;
  }>(),
  {
    initialThumbnailUrl: null,
    gitInitialized: false,
    submitting: false,
    formError: null,
    removingGit: false,
  },
);

const emit = defineEmits<{
  submit: [values: ProjectFormValues];
  removeGit: [];
}>();

interface ValidatorProps<T> {
  value: T;
}

interface ChangeableField<T> {
  handleChange: (value: T) => void;
}

interface ValidationState {
  meta: {
    errors: ReadonlyArray<unknown>;
    isTouched: boolean;
    isBlurred: boolean;
  };
}

const idPrefix = useId();
const submitAttempted = ref(false);
const aliasEdited = ref(props.mode === "edit");
const serverErrors = ref<Partial<Record<keyof ProjectFormValues, string>>>({});

const thumbnailPreviewUrl = ref<string | null>(props.initialThumbnailUrl);
const thumbnailSourcePath = ref<string | null>(props.initialValues.thumbnailSourcePath);
const thumbnailFileName = ref<string | null>(null);
const thumbnailLoading = ref(false);
const thumbnailLocalError = ref<string | null>(null);

const form = useForm({
  defaultValues: props.initialValues,
  onSubmit: ({ value }) => {
    emit("submit", {
      ...value,
      thumbnailSourcePath: thumbnailSourcePath.value,
    });
  },
});

const nameValidators = {
  onBlur: ({ value }: ValidatorProps<string>) => validateName(value),
  onSubmit: ({ value }: ValidatorProps<string>) => validateName(value),
};

const aliasValidators = {
  onChange: ({ value }: ValidatorProps<string>) => validateAlias(value),
  onBlur: ({ value }: ValidatorProps<string>) => validateAlias(value),
  onSubmit: ({ value }: ValidatorProps<string>) => validateAlias(value),
};

const descriptionValidators = {
  onChange: ({ value }: ValidatorProps<string>) => validateDescription(value),
  onBlur: ({ value }: ValidatorProps<string>) => validateDescription(value),
  onSubmit: ({ value }: ValidatorProps<string>) => validateDescription(value),
};

const projectTypeValidators = {
  onBlur: ({ value }: ValidatorProps<string>) => validateProjectType(value),
  onSubmit: ({ value }: ValidatorProps<string>) => validateProjectType(value),
};

const gitUrlValidators = {
  onChange: ({ value }: ValidatorProps<string>) =>
    validateGitRepositoryUrl(value, Boolean(form.getFieldValue("useGit"))),
  onBlur: ({ value }: ValidatorProps<string>) =>
    validateGitRepositoryUrl(value, Boolean(form.getFieldValue("useGit"))),
  onSubmit: ({ value }: ValidatorProps<string>) =>
    validateGitRepositoryUrl(value, Boolean(form.getFieldValue("useGit"))),
};

const thumbnailError = computed(
  () => serverErrors.value.thumbnailSourcePath ?? thumbnailLocalError.value ?? undefined,
);

function characterCount(value: string): number {
  return [...value].length;
}

function onCancelClick(event: MouseEvent): void {
  if (props.submitting) event.preventDefault();
}

function firstErrorMessage(errors: ReadonlyArray<unknown>): string | undefined {
  for (const error of errors) {
    if (typeof error === "string" && error.trim()) return error;
    if (error && typeof error === "object" && "message" in error) {
      const message = (error as { message?: unknown }).message;
      if (typeof message === "string" && message.trim()) return message;
    }
  }
  return undefined;
}

function fieldError(name: keyof ProjectFormValues, state: ValidationState): string | undefined {
  if (serverErrors.value[name]) return serverErrors.value[name];
  if (!submitAttempted.value && !state.meta.isTouched && !state.meta.isBlurred) {
    return undefined;
  }
  return firstErrorMessage(state.meta.errors);
}

function clearServerError(name: keyof ProjectFormValues): void {
  if (!serverErrors.value[name]) return;
  const next = { ...serverErrors.value };
  delete next[name];
  serverErrors.value = next;
}

function onNameInput(field: ChangeableField<string>, value: string): void {
  clearServerError("name");
  field.handleChange(value);
  if (!aliasEdited.value) {
    clearServerError("alias");
    form.setFieldValue("alias", deriveAlias(value));
    void form.validateField("alias", "change");
  }
}

function onAliasInput(field: ChangeableField<string>, value: string): void {
  aliasEdited.value = true;
  clearServerError("alias");
  field.handleChange(value);
}

function onDescriptionInput(field: ChangeableField<string>, value: string): void {
  clearServerError("description");
  field.handleChange(value);
}

function onProjectTypeChange(field: ChangeableField<ProjectType>, value: string): void {
  clearServerError("projectType");
  field.handleChange(value as ProjectType);
}

function onUseGitChange(field: ChangeableField<boolean>, value: boolean): void {
  field.handleChange(value);
  clearServerError("gitRepositoryUrl");
  void form.validateField("gitRepositoryUrl", "change");
}

function onGitRepositoryUrlInput(field: ChangeableField<string>, value: string): void {
  clearServerError("gitRepositoryUrl");
  field.handleChange(value);
}

function fileNameFromPath(path: string): string {
  const parts = path.split(/[\\/]/);
  return parts[parts.length - 1] || path;
}

async function onPickThumbnail(): Promise<void> {
  if (thumbnailLoading.value || props.submitting) return;
  thumbnailLocalError.value = null;
  clearServerError("thumbnailSourcePath");

  try {
    const path = await pickThumbnailFile();
    if (!path) return;
    thumbnailLoading.value = true;
    const preview = await previewProjectThumbnail(path);
    thumbnailPreviewUrl.value = preview;
    thumbnailSourcePath.value = path;
    thumbnailFileName.value = fileNameFromPath(path);
    form.setFieldValue("thumbnailSourcePath", path);
  } catch (error) {
    const mapped = mapBackendError(error);
    thumbnailLocalError.value =
      mapped.fieldErrors.thumbnailSourcePath ??
      mapped.formError ??
      getErrorMessage(error, "Could not load the selected image.");
  } finally {
    thumbnailLoading.value = false;
  }
}

async function onFormSubmit(): Promise<void> {
  if (props.submitting) return;
  submitAttempted.value = true;
  await form.handleSubmit();
}

function focusField(name: keyof ProjectFormValues): void {
  const elementId =
    name === "thumbnailSourcePath"
      ? `${idPrefix}-thumbnail-button`
      : name === "projectType"
        ? `${idPrefix}-projectType`
        : name === "gitRepositoryUrl"
          ? `${idPrefix}-git-url`
          : name === "useGit"
            ? `${idPrefix}-useGit`
            : `${idPrefix}-${name}`;
  document.getElementById(elementId)?.focus();
}

function setFieldErrors(errors: Partial<Record<keyof ProjectFormValues, string>>): void {
  serverErrors.value = { ...errors };
  submitAttempted.value = true;
  const first = (Object.keys(errors) as Array<keyof ProjectFormValues>)[0];
  if (first) {
    void nextTick(() => focusField(first));
  }
}

function clearFieldErrors(): void {
  serverErrors.value = {};
}

defineExpose({ setFieldErrors, clearFieldErrors });
</script>

<template>
  <form class="flex flex-col gap-6" novalidate @submit.prevent="onFormSubmit">
    <section class="rounded-lg border border-border bg-surface p-6">
      <div>
        <h2 class="text-base font-semibold text-text-primary">Basics</h2>
        <p class="mt-1 text-sm leading-6 text-text-secondary">
          Core details used to identify this project in your PyLot workspace.
        </p>
      </div>

      <div class="mt-5 flex flex-col gap-5">
        <form.Field name="name" :validators="nameValidators" v-slot="{ field, state }">
          <div>
            <label :for="`${idPrefix}-name`" class="text-sm font-medium text-text-primary">
              Name <span class="text-danger" aria-hidden="true">*</span>
            </label>
            <input
              :id="`${idPrefix}-name`"
              type="text"
              class="mt-2 flex h-10 w-full rounded-md border bg-surface px-3 text-sm text-text-primary placeholder:text-text-muted transition-colors duration-150 focus-visible:outline-none focus-visible:ring-2 disabled:cursor-not-allowed disabled:bg-surface-secondary disabled:text-text-muted"
              :class="fieldError('name', state)
                ? 'border-danger focus-visible:ring-danger/20'
                : 'border-border focus-visible:ring-primary/20'"
              :value="state.value"
              placeholder="My project"
              required
              :disabled="submitting"
              :aria-invalid="Boolean(fieldError('name', state))"
              :aria-describedby="fieldError('name', state) ? `${idPrefix}-name-error` : undefined"
              @input="onNameInput(field, ($event.target as HTMLInputElement).value)"
              @blur="field.handleBlur()"
            />
            <p
              v-if="fieldError('name', state)"
              :id="`${idPrefix}-name-error`"
              class="mt-1.5 text-xs font-medium text-danger"
            >
              {{ fieldError('name', state) }}
            </p>
          </div>
        </form.Field>

        <form.Field name="alias" :validators="aliasValidators" v-slot="{ field, state }">
          <div>
            <label :for="`${idPrefix}-alias`" class="text-sm font-medium text-text-primary">
              Alias <span class="text-danger" aria-hidden="true">*</span>
            </label>
            <input
              :id="`${idPrefix}-alias`"
              type="text"
              class="mt-2 flex h-10 w-full rounded-md border bg-surface px-3 text-sm text-text-primary placeholder:text-text-muted transition-colors duration-150 focus-visible:outline-none focus-visible:ring-2 disabled:cursor-not-allowed disabled:bg-surface-secondary disabled:text-text-muted"
              :class="fieldError('alias', state)
                ? 'border-danger focus-visible:ring-danger/20'
                : 'border-border focus-visible:ring-primary/20'"
              :value="state.value"
              placeholder="my-project"
              required
              :disabled="submitting"
              :aria-invalid="Boolean(fieldError('alias', state))"
              :aria-describedby="fieldError('alias', state) ? `${idPrefix}-alias-error` : `${idPrefix}-alias-helper`"
              @input="onAliasInput(field, ($event.target as HTMLInputElement).value)"
              @blur="field.handleBlur()"
            />
            <p v-if="fieldError('alias', state)" :id="`${idPrefix}-alias-error`" class="mt-1.5 text-xs font-medium text-danger">
              {{ fieldError('alias', state) }}
            </p>
            <p v-else :id="`${idPrefix}-alias-helper`" class="mt-1.5 text-xs leading-5 text-text-muted">
              Auto-filled from the project name. Use lowercase letters, numbers, and hyphens.
            </p>
          </div>
        </form.Field>

        <form.Field name="description" :validators="descriptionValidators" v-slot="{ field, state }">
          <div>
            <div class="flex items-center justify-between gap-3">
              <label :for="`${idPrefix}-description`" class="text-sm font-medium text-text-primary">
                Description
              </label>
              <span
                class="text-xs"
                :class="characterCount(String(state.value ?? '')) > MAX_DESCRIPTION_LENGTH ? 'font-medium text-danger' : 'text-text-muted'"
              >
                {{ characterCount(String(state.value ?? "")) }} / {{ MAX_DESCRIPTION_LENGTH }}
              </span>
            </div>
            <textarea
              :id="`${idPrefix}-description`"
              rows="4"
              class="mt-2 flex w-full rounded-md border bg-surface px-3 py-2 text-sm leading-6 text-text-primary placeholder:text-text-muted transition-colors duration-150 focus-visible:outline-none focus-visible:ring-2 disabled:cursor-not-allowed disabled:bg-surface-secondary disabled:text-text-muted"
              :class="fieldError('description', state)
                ? 'border-danger focus-visible:ring-danger/20'
                : 'border-border focus-visible:ring-primary/20'"
              :value="state.value"
              placeholder="Describe what this project is about."
              :disabled="submitting"
              :aria-invalid="Boolean(fieldError('description', state))"
              :aria-describedby="fieldError('description', state) ? `${idPrefix}-description-error` : undefined"
              @input="onDescriptionInput(field, ($event.target as HTMLTextAreaElement).value)"
              @blur="field.handleBlur()"
            ></textarea>
            <p v-if="fieldError('description', state)" :id="`${idPrefix}-description-error`" class="mt-1.5 text-xs font-medium text-danger">
              {{ fieldError('description', state) }}
            </p>
          </div>
        </form.Field>

        <form.Field name="projectType" :validators="projectTypeValidators" v-slot="{ field, state }">
          <div>
            <label :for="`${idPrefix}-projectType`" class="text-sm font-medium text-text-primary">
              Project type <span class="text-danger" aria-hidden="true">*</span>
            </label>
            <select
              :id="`${idPrefix}-projectType`"
              class="mt-2 flex h-10 w-full rounded-md border bg-surface px-3 text-sm text-text-primary transition-colors duration-150 focus-visible:outline-none focus-visible:ring-2 disabled:cursor-not-allowed disabled:bg-surface-secondary disabled:text-text-muted"
              :class="fieldError('projectType', state)
                ? 'border-danger focus-visible:ring-danger/20'
                : 'border-border focus-visible:ring-primary/20'"
              :value="state.value"
              :disabled="mode === 'edit' || submitting"
              :aria-invalid="Boolean(fieldError('projectType', state))"
              :aria-describedby="fieldError('projectType', state)
                ? `${idPrefix}-projectType-error`
                : mode === 'edit'
                  ? `${idPrefix}-projectType-helper`
                  : undefined"
              @change="onProjectTypeChange(field, ($event.target as HTMLSelectElement).value)"
              @blur="field.handleBlur()"
            >
              <option v-for="option in PROJECT_TYPE_OPTIONS" :key="option.value" :value="option.value">
                {{ option.label }}
              </option>
            </select>
            <p v-if="fieldError('projectType', state)" :id="`${idPrefix}-projectType-error`" class="mt-1.5 text-xs font-medium text-danger">
              {{ fieldError('projectType', state) }}
            </p>
            <p v-else-if="mode === 'edit'" :id="`${idPrefix}-projectType-helper`" class="mt-1.5 text-xs leading-5 text-text-muted">
              Project type cannot be changed after creation.
            </p>
          </div>
        </form.Field>

        <ThumbnailPicker
          :preview-url="thumbnailPreviewUrl"
          :selected-file-name="thumbnailFileName"
          :loading="thumbnailLoading"
          :disabled="submitting"
          :error="thumbnailError"
          :button-id="`${idPrefix}-thumbnail-button`"
          @pick="onPickThumbnail"
        />

        <form.Field name="useGit" v-slot="{ field, state }">
          <div>
            <label
              :for="`${idPrefix}-useGit`"
              class="inline-flex items-start gap-2 text-sm text-text-primary"
              :class="gitInitialized || gitAvailable !== true || submitting ? 'cursor-not-allowed opacity-70' : 'cursor-pointer'"
            >
              <input
                :id="`${idPrefix}-useGit`"
                type="checkbox"
                class="mt-0.5 h-4 w-4 rounded border-border accent-primary focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary/20"
                :checked="state.value"
                :disabled="gitInitialized || gitAvailable !== true || submitting"
                @change="onUseGitChange(field, ($event.target as HTMLInputElement).checked)"
              />
              <span>Use git</span>
            </label>
            <p class="mt-1.5 text-xs leading-5 text-text-muted">
              <template v-if="gitInitialized">
                Git is initialized for this project.
              </template>
              <template v-else-if="gitAvailable === null">
                Checking Git availability...
              </template>
              <template v-else-if="!gitAvailable">
                Git is not installed or not available on this system.
              </template>
              <template v-else>
                Initialize a Git repository and configure a remote for this project.
              </template>
            </p>
          </div>
        </form.Field>
      </div>
    </section>

    <form.Subscribe
      :selector="(state) => ({ useGit: state.values.useGit, gitPushOnSave: state.values.gitPushOnSave })"
      v-slot="gitState"
    >
      <form.Field name="gitRepositoryUrl" :validators="gitUrlValidators" v-slot="{ field, state }">
        <GitSettingsCard
          v-if="gitInitialized || gitState.useGit"
          :repository-url="state.value"
          :repository-url-error="fieldError('gitRepositoryUrl', state)"
          :push-on-save="gitState.gitPushOnSave"
          :disabled="gitInitialized || submitting"
          :show-push-on-save="!gitInitialized"
          :show-remove-git="mode === 'edit' && gitInitialized"
          :git-initialized="gitInitialized"
          :removing-git="removingGit"
          :url-input-id="`${idPrefix}-git-url`"
          @update:repository-url="onGitRepositoryUrlInput(field, $event)"
          @update:push-on-save="form.setFieldValue('gitPushOnSave', $event)"
          @remove-git="emit('removeGit')"
        />
      </form.Field>
    </form.Subscribe>

    <div
      v-if="props.formError"
      role="alert"
      class="rounded-lg border border-danger/30 bg-danger/5 px-4 py-3 text-sm font-medium leading-6 text-danger"
    >
      {{ props.formError }}
    </div>

    <div class="flex flex-col-reverse gap-3 sm:flex-row sm:justify-end">
      <RouterLink
        to="/"
        class="inline-flex h-10 items-center justify-center rounded-md border border-border bg-surface px-4 text-sm font-medium text-text-primary transition-colors duration-150 hover:bg-surface-secondary focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary/20"
        :class="submitting ? 'pointer-events-none opacity-60' : ''"
        :aria-disabled="submitting"
        @click="onCancelClick"
      >
        Cancel
      </RouterLink>
      <button
        type="submit"
        class="inline-flex h-10 items-center justify-center rounded-md bg-primary px-4 text-sm font-medium text-primary-foreground transition-colors duration-150 hover:bg-primary-hover focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary/20 disabled:cursor-not-allowed disabled:opacity-60"
        :disabled="submitting"
      >
        <template v-if="submitting">
          {{ mode === "create" ? "Creating..." : "Saving..." }}
        </template>
        <template v-else>
          {{ mode === "create" ? "Create project" : "Save changes" }}
        </template>
      </button>
    </div>
  </form>
</template>
