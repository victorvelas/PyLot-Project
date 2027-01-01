<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { useRoute, useRouter } from "vue-router";
import AppLayout from "../components/layout/AppLayout.vue";
import BackToProjectsLink from "../components/layout/BackToProjectsLink.vue";
import ConfirmDialog from "../components/ui/ConfirmDialog.vue";
import ProjectForm from "../components/projects/ProjectForm.vue";
import { useNotifications } from "../composables/useNotifications";
import {
  checkGitAvailable,
  deleteProject,
  getProject,
  getProjectGitStatus,
  getProjectThumbnail,
  openProjectFolder,
  removeProjectGit,
  updateProject,
} from "../services/projects";
import type { Project, ProjectFormValues, UpdateProjectInput } from "../types/projects";
import { getErrorMessage, mapBackendError } from "../utils/projectForm";

const route = useRoute();
const router = useRouter();
const { notifySuccess, notifyWarning, notifyError } = useNotifications();

const projectId = computed(() => String(route.params.projectId ?? ""));

const project = ref<Project | null>(null);
const gitInitialized = ref(false);
const gitAvailable = ref<boolean | null>(null);
const currentThumbnailUrl = ref<string | null>(null);
const loading = ref(true);
const loadError = ref<string | null>(null);
const submitting = ref(false);
const formError = ref<string | null>(null);
const formResetKey = ref(0);
const formRef = ref<InstanceType<typeof ProjectForm> | null>(null);

const removeGitDialogOpen = ref(false);
const removingGit = ref(false);
const deleteDialogOpen = ref(false);
const deleting = ref(false);
const revealingFolder = ref(false);

let activeRequestId = 0;

const initialValues = computed<ProjectFormValues | null>(() => {
  if (!project.value) return null;
  const initialized = gitInitialized.value;
  return {
    name: project.value.name,
    alias: project.value.alias,
    description: project.value.description,
    thumbnailSourcePath: null,
    projectType: project.value.project_type,
    useGit: initialized ? true : false,
    gitRepositoryUrl: project.value.git_repository_url ?? "",
    gitPushOnSave: initialized ? project.value.git_push_on_save : false,
  };
});

async function loadThumbnailUrl(loadedProject: Project): Promise<void> {
  const path = loadedProject.thumbnail?.trim();
  if (!path) {
    currentThumbnailUrl.value = null;
    return;
  }
  try {
    currentThumbnailUrl.value = await getProjectThumbnail(path);
  } catch {
    currentThumbnailUrl.value = null;
  }
}

async function loadGitAvailability(): Promise<void> {
  try {
    const availability = await checkGitAvailable();
    gitAvailable.value = availability.installed;
  } catch (error) {
    gitAvailable.value = false;
    notifyError(getErrorMessage(error, "Could not check Git availability."));
  }
}

async function loadProject(): Promise<void> {
  const id = projectId.value;
  const requestId = ++activeRequestId;
  loading.value = true;
  loadError.value = null;
  formError.value = null;

  if (!id) {
    loading.value = false;
    loadError.value = "Project not found.";
    return;
  }

  try {
    const [loadedProject, gitStatus] = await Promise.all([
      getProject(id),
      getProjectGitStatus(id),
    ]);
    if (requestId !== activeRequestId) return;

    project.value = loadedProject;
    gitInitialized.value = gitStatus.git_initialized;
    await loadThumbnailUrl(loadedProject);
    if (requestId !== activeRequestId) return;
    await loadGitAvailability();
  } catch (error) {
    if (requestId !== activeRequestId) return;
    project.value = null;
    loadError.value = getErrorMessage(error, "Could not load the project.");
  } finally {
    if (requestId === activeRequestId) {
      loading.value = false;
    }
  }
}

watch(projectId, () => {
  formResetKey.value += 1;
  void loadProject();
}, { immediate: true });

async function onSubmit(values: ProjectFormValues): Promise<void> {
  if (!project.value || submitting.value) return;
  submitting.value = true;
  formError.value = null;
  formRef.value?.clearFieldErrors();

  const initialized = gitInitialized.value;
  const input: UpdateProjectInput = {
    name: values.name.trim(),
    alias: project.value.alias,
    description: values.description,
    useGit: initialized ? true : values.useGit,
    gitRepositoryUrl: initialized
      ? project.value.git_repository_url ?? ""
      : values.useGit
        ? values.gitRepositoryUrl.trim()
        : null,
    gitPushOnSave: initialized
      ? project.value.git_push_on_save
      : values.useGit
        ? values.gitPushOnSave
        : false,
    thumbnailSourcePath: values.thumbnailSourcePath,
  };

  try {
    const updated = await updateProject(projectId.value, input);
    project.value = updated;
    if (updated.use_git) {
      gitInitialized.value = true;
    }
    await loadThumbnailUrl(updated);
    formResetKey.value += 1;
    notifySuccess("Project updated successfully.");
  } catch (error) {
    const mapped = mapBackendError(error);
    if (Object.keys(mapped.fieldErrors).length > 0) {
      formRef.value?.setFieldErrors(mapped.fieldErrors);
    }
    if (mapped.formError) {
      if (mapped.formError.startsWith("Project was saved locally")) {
        notifyError(mapped.formError);
        await loadProject();
        formResetKey.value += 1;
        return;
      }
      formError.value = mapped.formError;
      notifyError(mapped.formError);
    }
  } finally {
    submitting.value = false;
  }
}

function requestRemoveGit(): void {
  if (removingGit.value || !gitInitialized.value) return;
  removeGitDialogOpen.value = true;
}

function cancelRemoveGit(): void {
  if (removingGit.value) return;
  removeGitDialogOpen.value = false;
}

async function confirmRemoveGit(): Promise<void> {
  if (removingGit.value) return;
  removingGit.value = true;
  try {
    const updated = await removeProjectGit(projectId.value);
    project.value = updated;
    gitInitialized.value = false;
    formError.value = null;
    formResetKey.value += 1;
    removeGitDialogOpen.value = false;
    notifySuccess("Git repository removed.");
  } catch (error) {
    removeGitDialogOpen.value = false;
    notifyError(getErrorMessage(error, "Could not remove the Git repository."));
  } finally {
    removingGit.value = false;
  }
}

function requestDelete(): void {
  if (deleting.value) return;
  deleteDialogOpen.value = true;
}

function cancelDelete(): void {
  if (deleting.value) return;
  deleteDialogOpen.value = false;
}

async function confirmDelete(): Promise<void> {
  if (deleting.value || !project.value) return;
  deleting.value = true;
  try {
    const result = await deleteProject(projectId.value);
    deleteDialogOpen.value = false;
    notifySuccess("Project deleted successfully.");
    if (result.warning) {
      notifyWarning(result.warning);
    }
    await router.push("/");
  } catch (error) {
    deleteDialogOpen.value = false;
    notifyError(getErrorMessage(error, "Could not delete the project."));
  } finally {
    deleting.value = false;
  }
}

function retryLoad(): void {
  void loadProject();
}

async function revealProjectFolder(): Promise<void> {
  if (revealingFolder.value) return;
  revealingFolder.value = true;
  try {
    await openProjectFolder(projectId.value);
  } catch (error) {
    notifyError(getErrorMessage(error, "Could not open the project folder."));
  } finally {
    revealingFolder.value = false;
  }
}
</script>

<template>
  <AppLayout
    title="Edit project"
    :description="project ? `Update the details for ${project.name}.` : null"
  >
    <template #header-actions>
      <BackToProjectsLink />
      <button
        v-if="project"
        type="button"
        class="inline-flex h-10 items-center justify-center gap-2 rounded-md border border-border bg-surface px-4 text-sm font-medium text-text-primary transition-colors duration-150 hover:bg-surface-secondary focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary/20 disabled:cursor-not-allowed disabled:opacity-60"
        :disabled="revealingFolder || !project.project_dir"
        :aria-busy="revealingFolder"
        @click="revealProjectFolder"
      >
        <svg viewBox="0 0 24 24" class="h-4 w-4" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true">
          <path d="M3 7.5A1.5 1.5 0 0 1 4.5 6h5l1.5 1.5H19.5A1.5 1.5 0 0 1 21 9v7.5a1.5 1.5 0 0 1-1.5 1.5h-15A1.5 1.5 0 0 1 3 16.5z" stroke-linejoin="round" />
        </svg>
        Reveal in file explorer
      </button>
    </template>

    <section
      v-if="loading"
      class="rounded-lg border border-border bg-surface px-6 py-16 text-center"
      aria-live="polite"
    >
        <div class="mx-auto flex max-w-sm flex-col items-center gap-4">
          <div class="h-10 w-10 animate-spin rounded-full border-2 border-border border-t-primary" aria-hidden="true"></div>
          <div>
            <h2 class="text-base font-semibold text-text-primary">Loading project</h2>
            <p class="mt-2 text-sm leading-6 text-text-secondary">
              Fetching project details from local storage.
            </p>
          </div>
        </div>
      </section>

      <section
        v-else-if="loadError"
        class="rounded-lg border border-[#FECACA] bg-[#FEF2F2] px-6 py-8"
        role="alert"
      >
        <div class="flex flex-col gap-4 sm:flex-row sm:items-start sm:justify-between">
          <div>
            <h2 class="text-base font-semibold text-[#991B1B]">Could not load project</h2>
            <p class="mt-2 text-sm leading-6 text-[#B91C1C]">{{ loadError }}</p>
          </div>
          <button
            type="button"
            class="inline-flex h-10 items-center justify-center rounded-md border border-[#FCA5A5] bg-white px-4 text-sm font-medium text-[#991B1B] transition-colors duration-150 hover:bg-[#FEF2F2] focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-danger/20"
            @click="retryLoad"
          >
            Retry
          </button>
        </div>
      </section>

      <template v-else-if="project && initialValues">
        <ProjectForm
          :key="formResetKey"
          ref="formRef"
          mode="edit"
          :initial-values="initialValues"
          :initial-thumbnail-url="currentThumbnailUrl"
          :git-available="gitAvailable"
          :git-initialized="gitInitialized"
          :submitting="submitting"
          :form-error="formError"
          :removing-git="removingGit"
          @submit="onSubmit"
          @remove-git="requestRemoveGit"
        />

      <section class="rounded-lg border border-danger/30 bg-surface p-6">
        <h2 class="text-base font-semibold text-text-primary">Danger zone</h2>
        <p class="mt-1 text-sm leading-6 text-text-secondary">
          Deleting this project removes its record from PyLot and deletes its managed project folder.
        </p>
        <button
          type="button"
          class="mt-4 inline-flex h-10 items-center justify-center rounded-md bg-danger px-4 text-sm font-medium text-white transition-colors duration-150 hover:bg-danger/90 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-danger/20 disabled:cursor-not-allowed disabled:opacity-60"
          :disabled="submitting || deleting"
          @click="requestDelete"
        >
          Delete project
        </button>
      </section>
    </template>

    <ConfirmDialog
      :open="removeGitDialogOpen"
      title="Remove git?"
      message="This removes only the .git directory from the project folder. Your project files will not be deleted."
      confirm-label="Remove git"
      tone="danger"
      :busy="removingGit"
      @confirm="confirmRemoveGit"
      @cancel="cancelRemoveGit"
    />

    <ConfirmDialog
      :open="deleteDialogOpen"
      title="Delete project?"
      message="Are you sure you want to delete this project?"
      confirm-label="Delete"
      tone="danger"
      :busy="deleting"
      @confirm="confirmDelete"
      @cancel="cancelDelete"
    />
  </AppLayout>
</template>
