use std::io::ErrorKind;
use std::process::Command;

use crate::models::git::GitAvailability;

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
