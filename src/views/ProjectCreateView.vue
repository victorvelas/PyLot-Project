<script setup lang="ts">
import { onMounted, ref } from "vue";
import { RouterLink, useRouter } from "vue-router";
import ProjectForm from "../components/projects/ProjectForm.vue";
import { useNotifications } from "../composables/useNotifications";
import { checkGitAvailable, createProject } from "../services/projects";
import type { CreateProjectInput, ProjectFormValues } from "../types/projects";
import { getErrorMessage, mapBackendError } from "../utils/projectForm";

const router = useRouter();
const { notifySuccess, notifyError } = useNotifications();

const formRef = ref<InstanceType<typeof ProjectForm> | null>(null);
const gitAvailable = ref<boolean | null>(null);
const submitting = ref(false);
const formError = ref<string | null>(null);

const initialValues: ProjectFormValues = {
  name: "",
  alias: "",
  description: "",
  thumbnailSourcePath: null,
  projectType: "other",
  useGit: false,
  gitRepositoryUrl: "",
  gitPushOnSave: false,
};

onMounted(async () => {
  try {
    const availability = await checkGitAvailable();
    gitAvailable.value = availability.installed;
  } catch (error) {
    gitAvailable.value = false;
    notifyError(getErrorMessage(error, "Could not check Git availability."));
  }
});

async function onSubmit(values: ProjectFormValues): Promise<void> {
  if (submitting.value) return;
  submitting.value = true;
  formError.value = null;
  formRef.value?.clearFieldErrors();

  const input: CreateProjectInput = {
    name: values.name.trim(),
    alias: values.alias.trim(),
    description: values.description,
    projectType: values.projectType,
    useGit: values.useGit,
    gitRepositoryUrl: values.useGit ? values.gitRepositoryUrl.trim() : null,
    gitPushOnSave: values.useGit ? values.gitPushOnSave : false,
    thumbnailSourcePath: values.thumbnailSourcePath,
  };

  try {
    await createProject(input);
    notifySuccess("Project created successfully.");
    await router.push("/");
  } catch (error) {
    const mapped = mapBackendError(error);
    if (Object.keys(mapped.fieldErrors).length > 0) {
      formRef.value?.setFieldErrors(mapped.fieldErrors);
    }
    if (mapped.formError) {
      if (mapped.formError.startsWith("Project was saved locally")) {
        notifyError(mapped.formError);
        await router.push("/");
        return;
      }
      formError.value = mapped.formError;
      notifyError(mapped.formError);
    }
  } finally {
    submitting.value = false;
  }
}
</script>

<template>
  <main class="min-h-screen bg-bg px-4 py-6 sm:px-6 lg:px-8">
    <div class="mx-auto flex w-full max-w-3xl flex-col gap-6">
      <header class="border-b border-border pb-6">
        <RouterLink
          to="/"
          class="inline-flex items-center gap-1.5 rounded-sm text-sm font-medium text-text-secondary transition-colors duration-150 hover:text-text-primary focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary/20"
        >
          <svg viewBox="0 0 24 24" class="h-4 w-4" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true">
            <path d="m15 6-6 6 6 6" stroke-linecap="round" stroke-linejoin="round" />
          </svg>
          Projects
        </RouterLink>
        <p class="mt-4 text-sm font-medium tracking-wide text-text-secondary">PyLot</p>
        <h1 class="mt-2 text-3xl font-semibold tracking-tight text-text-primary">New project</h1>
        <p class="mt-3 text-sm leading-6 text-text-secondary">
          Add a project to your local PyLot workspace.
        </p>
      </header>

      <ProjectForm
        ref="formRef"
        mode="create"
        :initial-values="initialValues"
        :git-available="gitAvailable"
        :submitting="submitting"
        :form-error="formError"
        @submit="onSubmit"
      />
    </div>
  </main>
</template>
