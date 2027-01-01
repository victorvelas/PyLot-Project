import {
  PROJECT_TYPE_OPTIONS,
  type ProjectFormValues,
  type ProjectType,
} from "../types/projects";

export const MAX_DESCRIPTION_LENGTH = 500;

const ALIAS_PATTERN = /^[a-z0-9]+(?:-[a-z0-9]+)*$/;
const RESERVED_ALIAS = "thumbnail";

const FIELD_ERROR_PREFIXES: Record<string, keyof ProjectFormValues> = {
  name: "name",
  alias: "alias",
  description: "description",
  project_type: "projectType",
  git_repository_url: "gitRepositoryUrl",
  thumbnail: "thumbnailSourcePath",
};

export function deriveAlias(name: string): string {
  let alias = "";
  let lastWasHyphen = false;

  for (const character of name) {
    if (/[A-Za-z0-9]/.test(character)) {
      alias += character.toLowerCase();
      lastWasHyphen = false;
    } else if (!lastWasHyphen && alias.length > 0) {
      alias += "-";
      lastWasHyphen = true;
    }
  }

  const trimmed = alias.replace(/-+$/, "");
  return trimmed.length > 0 ? trimmed : "project";
}

export function validateName(value: string): string | undefined {
  if (!value.trim()) return "Project name is required.";
  return undefined;
}

export function validateAlias(value: string): string | undefined {
  const trimmed = value.trim();
  if (!trimmed) return "Project alias is required.";
  if (!ALIAS_PATTERN.test(trimmed)) {
    return "Use kebab-case: lowercase letters, numbers, and hyphens (e.g. my-project).";
  }
  if (trimmed === RESERVED_ALIAS) {
    return "The alias 'thumbnail' is reserved.";
  }
  return undefined;
}

export function validateDescription(value: string): string | undefined {
  if ([...value].length > MAX_DESCRIPTION_LENGTH) {
    return `Description must be ${MAX_DESCRIPTION_LENGTH} characters or fewer.`;
  }
  return undefined;
}

export function validateProjectType(value: string): string | undefined {
  if (!PROJECT_TYPE_OPTIONS.some((option) => option.value === value)) {
    return "Project type is required.";
  }
  return undefined;
}

export function validateGitRepositoryUrl(value: string, useGit: boolean): string | undefined {
  if (!useGit) return undefined;
  if (!value.trim()) return "Repository URL is required when Use git is enabled.";
  return undefined;
}

export function getErrorMessage(error: unknown, fallback: string): string {
  if (typeof error === "string" && error.trim()) return error.trim();
  if (error instanceof Error && error.message.trim()) return error.message.trim();
  return fallback;
}

export interface MappedBackendError {
  fieldErrors: Partial<Record<keyof ProjectFormValues, string>>;
  formError: string | null;
}

export function mapBackendError(error: unknown): MappedBackendError {
  const message = getErrorMessage(error, "An unexpected error occurred.");
  const match = /^([a-z_]+):\s*([\s\S]+)$/.exec(message);
  if (match) {
    const field = FIELD_ERROR_PREFIXES[match[1]];
    if (field) {
      return { fieldErrors: { [field]: match[2].trim() }, formError: null };
    }
  }
  return { fieldErrors: {}, formError: message };
}

export function isProjectType(value: string): value is ProjectType {
  return PROJECT_TYPE_OPTIONS.some((option) => option.value === value);
}
