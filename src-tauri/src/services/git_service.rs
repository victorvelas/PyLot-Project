use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use crate::models::git::GitAvailability;
use crate::models::project::README_FILE_NAME;

const GIT_UNAVAILABLE_MESSAGE: &str = "Git is not installed or not available in PATH.";
const INITIAL_COMMIT_MESSAGE: &str = "Repository initialization";

pub fn check_git_available() -> Result<GitAvailability, String> {
    let output = match Command::new("git").arg("--version").output() {
        Ok(output) => output,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return Ok(GitAvailability {
                installed: false,
                version: None,
            });
        }
        Err(error) => return Err(format!("Could not check Git availability: {error}")),
    };

    if !output.status.success() {
        return Ok(GitAvailability {
            installed: false,
            version: None,
        });
    }

    let version = String::from_utf8_lossy(&output.stdout).trim().to_string();
    Ok(GitAvailability {
        installed: true,
        version: if version.is_empty() { None } else { Some(version) },
    })
}

pub fn ensure_git_available() -> Result<(), String> {
    let availability = check_git_available()?;
    if availability.installed {
        Ok(())
    } else {
        Err(GIT_UNAVAILABLE_MESSAGE.to_string())
    }
}

pub fn has_git_metadata(project_dir: &Path) -> bool {
    fs::symlink_metadata(project_dir.join(".git")).is_ok()
}

pub fn bootstrap_project_git(
    project_dir: &Path,
    repository_url: &str,
    push_on_save: bool,
    readme_content: &str,
) -> Result<(), String> {
    ensure_git_available()?;

    if !project_dir.is_dir() {
        return Err("git initialization failed: Project folder is not available.".to_string());
    }

    run_bootstrap(project_dir, repository_url, push_on_save, readme_content)
        .map_err(|error| format!("Project was saved locally, but {error}"))
}

fn run_bootstrap(
    project_dir: &Path,
    repository_url: &str,
    push_on_save: bool,
    readme_content: &str,
) -> Result<(), String> {
    if !has_git_metadata(project_dir) {
        run_git_checked(project_dir, &["init"], "git initialization")?;
    }

    let readme_path = project_dir.join(README_FILE_NAME);
    if !readme_path.exists() {
        fs::write(&readme_path, readme_content).map_err(|error| {
            format!("creating '{README_FILE_NAME}' failed: {error}")
        })?;
    }

    run_git_checked(
        project_dir,
        &["add", README_FILE_NAME],
        "staging the README",
    )?;

    let head = run_git(project_dir, &["rev-parse", "--verify", "--quiet", "HEAD"])?;
    if !head.status.success() {
        run_git_checked(
            project_dir,
            &[
                "commit",
                "--allow-empty",
                "-m",
                INITIAL_COMMIT_MESSAGE,
            ],
            "creating the initial commit",
        )?;
    }

    configure_origin_remote(project_dir, repository_url)?;

    if push_on_save {
        push_current_branch(project_dir)?;
    }

    Ok(())
}

fn configure_origin_remote(project_dir: &Path, repository_url: &str) -> Result<(), String> {
    let existing = run_git(project_dir, &["remote", "get-url", "origin"])?;
    if existing.status.success() {
        run_git_checked(
            project_dir,
            &["remote", "set-url", "origin", repository_url],
            "git remote configuration",
        )?;
    } else {
        run_git_checked(
            project_dir,
            &["remote", "add", "origin", repository_url],
            "git remote configuration",
        )?;
    }

    Ok(())
}

fn push_current_branch(project_dir: &Path) -> Result<(), String> {
    let branch_output = run_git_checked(
        project_dir,
        &["rev-parse", "--abbrev-ref", "HEAD"],
        "resolving the current branch",
    )?;
    let branch = String::from_utf8_lossy(&branch_output.stdout)
        .trim()
        .to_string();
    if branch.is_empty() || branch == "HEAD" {
        return Err("resolving the current branch failed: no active branch".to_string());
    }

    run_git_checked(
        project_dir,
        &["push", "-u", "origin", &branch],
        "initial push",
    )?;

    Ok(())
}

fn run_git(project_dir: &Path, args: &[&str]) -> Result<Output, String> {
    Command::new("git")
        .args(args)
        .current_dir(project_dir)
        .output()
        .map_err(|error| match error.kind() {
            ErrorKind::NotFound => GIT_UNAVAILABLE_MESSAGE.to_string(),
            _ => format!("Could not run git: {error}"),
        })
}

fn run_git_checked(project_dir: &Path, args: &[&str], step: &str) -> Result<Output, String> {
    let output = run_git(project_dir, args)?;
    if !output.status.success() {
        return Err(format!("{step} failed: {}", failure_details(&output)));
    }
    Ok(output)
}

fn failure_details(output: &Output) -> String {
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    if !stderr.is_empty() {
        return stderr;
    }

    let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if !stdout.is_empty() {
        return stdout;
    }

    format!("git exited with status {}", output.status)
}

pub fn resolve_git_metadata_path(project_dir: &Path) -> Result<Option<PathBuf>, String> {
    let project_metadata = fs::symlink_metadata(project_dir).map_err(|error| {
        format!("Could not inspect project folder: {error}")
    })?;
    if project_metadata.file_type().is_symlink() || !project_metadata.is_dir() {
        return Err("Project folder is not a regular directory.".to_string());
    }

    let git_path = project_dir.join(".git");
    let git_metadata = match fs::symlink_metadata(&git_path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("Could not inspect Git metadata: {error}")),
    };
    if git_metadata.file_type().is_symlink() {
        return Err("Git metadata path is a symbolic link.".to_string());
    }

    let canonical_project = fs::canonicalize(project_dir)
        .map_err(|error| format!("Could not resolve project folder: {error}"))?;
    let canonical_git = fs::canonicalize(&git_path)
        .map_err(|error| format!("Could not resolve Git metadata: {error}"))?;
    if canonical_git.parent() != Some(canonical_project.as_path()) {
        return Err("Git metadata path is outside the project folder.".to_string());
    }

    Ok(Some(canonical_git))
}

pub fn remove_project_git_dir(project_dir: &Path) -> Result<(), String> {
    let Some(git_path) = resolve_git_metadata_path(project_dir)? else {
        return Ok(());
    };

    let metadata = fs::symlink_metadata(&git_path)
        .map_err(|error| format!("Could not inspect Git metadata: {error}"))?;
    if metadata.is_dir() {
        fs::remove_dir_all(&git_path)
            .map_err(|error| format!("Could not remove Git metadata: {error}"))
    } else {
        fs::remove_file(&git_path)
            .map_err(|error| format!("Could not remove Git metadata: {error}"))
    }
}
