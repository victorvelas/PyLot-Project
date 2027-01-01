<script setup lang="ts">
import { onMounted, ref } from "vue";
import { useRouter } from "vue-router";
import AppLayout from "../components/layout/AppLayout.vue";
import BackToProjectsLink from "../components/layout/BackToProjectsLink.vue";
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
  <AppLayout
    title="New project"
    description="Add a project to your local PyLot workspace."
  >
    <template #header-actions>
      <BackToProjectsLink />
    </template>

    <ProjectForm
      ref="formRef"
      mode="create"
      :initial-values="initialValues"
      :git-available="gitAvailable"
      :submitting="submitting"
      :form-error="formError"
      @submit="onSubmit"
    />
  </AppLayout>
</template>
