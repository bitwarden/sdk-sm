use std::{
    collections::HashMap,
    io::{IsTerminal, Read},
    process,
};

use bitwarden::{
    OrganizationId,
    secrets_manager::{
        SecretsManagerClient,
        secrets::{SecretIdentifiersByProjectRequest, SecretIdentifiersRequest, SecretsGetRequest},
    },
};
use color_eyre::eyre::{Result, bail};
use itertools::Itertools;
use uuid::Uuid;
use which::which;

use crate::{
    cli::{ACCESS_TOKEN_KEY_VAR_NAME, MACHINE_ACCOUNT_KEY_VAR_NAME, OIDC_TOKEN_FILE_VAR_NAME},
    util::{is_valid_posix_name, uuid_to_posix},
};

/// Raw OIDC token variable. bws reads the token from a file, but the variable is stripped anyway so
/// that a token in the parent environment never reaches a child.
const OIDC_TOKEN_VAR_NAME: &str = "BWS_OIDC_TOKEN";

/// Variables that carry bws credentials. They are never passed on to child processes.
const CREDENTIAL_VAR_NAMES: [&str; 4] = [
    ACCESS_TOKEN_KEY_VAR_NAME,
    MACHINE_ACCOUNT_KEY_VAR_NAME,
    OIDC_TOKEN_VAR_NAME,
    OIDC_TOKEN_FILE_VAR_NAME,
];

// Essential environment variables that should be preserved even when `--no-inherit-env` is used
const WINDOWS_ESSENTIAL_VARS: &[&str] = &["SystemRoot", "ComSpec", "windir"];

pub(crate) async fn run(
    client: SecretsManagerClient,
    organization_id: OrganizationId,
    project_id: Option<Uuid>,
    uuids_as_keynames: bool,
    no_inherit_env: bool,
    shell: Option<String>,
    command: Vec<String>,
) -> Result<i32> {
    let is_windows = std::env::consts::OS == "windows";

    let shell = shell.unwrap_or_else(|| {
        if is_windows {
            "powershell".to_string()
        } else {
            "sh".to_string()
        }
    });

    if which(&shell).is_err() {
        bail!("Shell '{}' not found", shell);
    }

    let user_command = if command.is_empty() {
        if std::io::stdin().is_terminal() {
            bail!("No command provided");
        }

        let mut buffer = String::new();
        std::io::stdin().read_to_string(&mut buffer)?;
        buffer
    } else {
        command.join(" ")
    };

    let res = if let Some(project_id) = project_id {
        client
            .secrets()
            .list_by_project(&SecretIdentifiersByProjectRequest { project_id })
            .await?
    } else {
        client
            .secrets()
            .list(&SecretIdentifiersRequest {
                organization_id: organization_id.into(),
            })
            .await?
    };

    let secret_ids = res.data.into_iter().map(|e| e.id).collect();
    let secrets = client
        .secrets()
        .get_by_ids(SecretsGetRequest { ids: secret_ids })
        .await?
        .data;

    if !uuids_as_keynames
        && let Some(duplicate) = secrets.iter().map(|s| &s.key).duplicates().next()
    {
        bail!(
            "Multiple secrets with name: '{}'. Use --uuids-as-keynames or use unique names for secrets",
            duplicate
        );
    }

    let environment: HashMap<String, String> = secrets
        .into_iter()
        .map(|s| {
            if uuids_as_keynames {
                (uuid_to_posix(&s.id), s.value)
            } else {
                (s.key, s.value)
            }
        })
        .inspect(|(k, _)| {
            if !is_valid_posix_name(k) {
                eprintln!(
                    "Warning: secret '{}' does not have a POSIX-compliant name",
                    k
                );
            }
        })
        .collect();

    let mut command = process::Command::new(shell);
    command
        .arg("-c")
        .arg(&user_command)
        .stdout(process::Stdio::inherit())
        .stderr(process::Stdio::inherit());

    configure_child_env(&mut command, no_inherit_env, is_windows, environment);

    // propagate the exit status from the child process
    match command.spawn() {
        Ok(mut child) => match child.wait() {
            Ok(exit_status) => Ok(exit_status.code().unwrap_or(1)),
            Err(e) => {
                bail!("Failed to wait for process: {}", e)
            }
        },
        Err(e) => {
            bail!("Failed to execute process: {}", e)
        }
    }
}

/// Sets up the environment of the child process.
///
/// None of the bws credential variables (access token, machine account key, OIDC token or token
/// file) ever reach the child, whether or not the rest of the environment is inherited.
fn configure_child_env(
    command: &mut process::Command,
    no_inherit_env: bool,
    is_windows: bool,
    environment: HashMap<String, String>,
) {
    if no_inherit_env {
        let path = std::env::var("PATH").unwrap_or_else(|_| match is_windows {
            true => "C:\\Windows;C:\\Windows\\System32".to_string(),
            false => "/bin:/usr/bin".to_string(),
        });

        command.env_clear();

        // Preserve essential PowerShell environment variables on Windows
        if is_windows {
            for &var in WINDOWS_ESSENTIAL_VARS {
                if let Ok(value) = std::env::var(var) {
                    command.env(var, value);
                }
            }
        }

        command.env("PATH", path); // PATH is always necessary
    }

    for var in CREDENTIAL_VAR_NAMES {
        command.env_remove(var);
    }
    command.envs(environment);
}

#[cfg(test)]
mod tests {
    use std::{collections::HashMap, ffi::OsStr, process::Command};

    use super::*;

    fn is_removed(command: &Command, var: &str) -> bool {
        command
            .get_envs()
            .any(|(k, v)| k == OsStr::new(var) && v.is_none())
    }

    fn is_set(command: &Command, var: &str) -> bool {
        command
            .get_envs()
            .any(|(k, v)| k == OsStr::new(var) && v.is_some())
    }

    fn secrets() -> HashMap<String, String> {
        HashMap::from([("DB_PASSWORD".to_string(), "hunter2".to_string())])
    }

    #[test]
    fn credential_vars_are_stripped_when_inheriting_the_environment() {
        let mut command = Command::new("sh");
        configure_child_env(&mut command, false, false, secrets());

        for var in [
            "BWS_ACCESS_TOKEN",
            "BWS_MACHINE_ACCOUNT_KEY",
            "BWS_OIDC_TOKEN",
            "BWS_OIDC_TOKEN_FILE",
        ] {
            assert!(is_removed(&command, var), "{var} must be removed");
        }
        assert!(is_set(&command, "DB_PASSWORD"));
    }

    #[test]
    fn credential_vars_are_stripped_with_no_inherit_env() {
        let mut command = Command::new("sh");
        configure_child_env(&mut command, true, false, secrets());

        for var in CREDENTIAL_VAR_NAMES {
            assert!(!is_set(&command, var), "{var} must not be set");
        }
        assert!(is_set(&command, "PATH"));
        assert!(is_set(&command, "DB_PASSWORD"));
    }

    #[test]
    fn credential_vars_never_reach_a_real_child() {
        for no_inherit_env in [false, true] {
            let mut command = Command::new("sh");
            command.arg("-c").arg(
                "echo \"${BWS_ACCESS_TOKEN}${BWS_MACHINE_ACCOUNT_KEY}${BWS_OIDC_TOKEN}${BWS_OIDC_TOKEN_FILE}\"",
            );
            // Simulate a parent environment that carries the credentials.
            for var in CREDENTIAL_VAR_NAMES {
                command.env(var, "leaked");
            }
            configure_child_env(&mut command, no_inherit_env, false, HashMap::new());

            let output = command.output().expect("sh should run");
            assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "");
        }
    }
}
