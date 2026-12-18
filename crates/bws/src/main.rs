use std::{path::PathBuf, sync::Arc};

use bitwarden::secrets_manager::{
    AccessToken, AccessTokenLoginRequest, ClientSettings, FileOidcTokenSource, OidcLoginRequest,
    SecretsManagerClient,
};
use bitwarden_cli::install_color_eyre;
use clap::{CommandFactory, Parser};
use color_eyre::eyre::{Result, bail};
use config::Profile;
use log::error;
use render::OutputSettings;

mod cli;
mod command;
mod config;
mod render;
mod state;
mod util;

use crate::cli::*;

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    process_commands().await
}

async fn process_commands() -> Result<()> {
    let cli = parse_cli();
    let color = cli.color;

    install_color_eyre(color)?;

    let Some(command) = cli.command else {
        let mut cmd = Cli::command();
        eprintln!("{}", cmd.render_help().ansi());
        std::process::exit(1);
    };

    // These commands don't require authentication, so we process them first
    match command {
        Commands::Completions { shell } => {
            return command::completions(shell);
        }
        Commands::Config {
            name,
            value,
            delete,
        } => {
            return command::config(
                name,
                value,
                delete,
                cli.profile,
                cli.access_token,
                cli.config_file,
            );
        }
        _ => (),
    }

    let credentials = Credentials::from_cli(
        cli.access_token,
        cli.oidc_token_file,
        cli.machine_account_key,
    )?;

    let profile = get_config_profile(
        &cli.server_url,
        &cli.profile,
        &cli.config_file,
        &credentials.default_profile_key(),
    )?;

    let settings = profile
        .clone()
        .map(|p| -> Result<_> {
            Ok(ClientSettings {
                identity_url: p.identity_url()?,
                api_url: p.api_url()?,
                ..Default::default()
            })
        })
        .transpose()?;

    let client = SecretsManagerClient::new(settings);

    match credentials {
        Credentials::AccessToken {
            access_token,
            access_token_id,
        } => {
            let state_file = match get_state_opt_out(&profile) {
                true => None,
                false => match state::get_state_file(
                    profile.and_then(|p| p.state_dir).map(Into::into),
                    access_token_id,
                ) {
                    Ok(state_file) => Some(state_file),
                    Err(e) => {
                        eprintln!(
                            "Warning: {}\nRetrieving the state file failed. Attempting to continue without using state. Please set \"state_dir\" in your config file to avoid authentication limits.",
                            e
                        );
                        None
                    }
                },
            };

            // Load session or return if no session exists
            let _ = client
                .auth()
                .login_access_token(&AccessTokenLoginRequest {
                    access_token,
                    state_file,
                })
                .await?;
        }
        Credentials::Oidc {
            machine_account_key,
            token_file,
        } => {
            // The session lives in memory only: no state file is read or written, and the
            // workload token is re-read from the file whenever the access token is renewed.
            client
                .login_oidc(OidcLoginRequest {
                    decrypt_key: machine_account_key.into(),
                    token_source: Arc::new(FileOidcTokenSource::new(token_file)),
                })
                .await?;
        }
    }

    let organization_id = match client.get_access_token_organization() {
        Some(id) => id,
        None => {
            error!("Access token isn't associated to an organization.");
            return Ok(());
        }
    };

    let output_settings = OutputSettings::new(cli.output, color);

    // And finally we process all the commands which require authentication
    match command {
        Commands::Project { cmd } => {
            command::project::process_command(cmd, client, organization_id, output_settings).await
        }

        Commands::Secret { cmd } => {
            command::secret::process_command(cmd, client, organization_id, output_settings).await
        }

        Commands::Run {
            command,
            shell,
            no_inherit_env,
            project_id,
            uuids_as_keynames,
        } => {
            let exit_code = command::run::run(
                client,
                organization_id,
                project_id,
                uuids_as_keynames,
                no_inherit_env,
                shell,
                command,
            )
            .await?;

            // exit with the exit code from the child process
            std::process::exit(exit_code);
        }

        Commands::Config { .. } | Commands::Completions { .. } => {
            unreachable!()
        }
    }
}

/// How bws authenticates, resolved from the command line and the environment.
enum Credentials {
    AccessToken {
        access_token: String,
        access_token_id: String,
    },
    Oidc {
        machine_account_key: String,
        token_file: PathBuf,
    },
}

impl Credentials {
    fn from_cli(
        access_token: Option<String>,
        oidc_token_file: Option<PathBuf>,
        machine_account_key: Option<String>,
    ) -> Result<Self> {
        match (access_token, oidc_token_file) {
            (Some(_), Some(_)) => {
                bail!("Use either an access token or an OIDC token file, not both")
            }
            (Some(access_token), None) => {
                let access_token_id = access_token
                    .parse::<AccessToken>()?
                    .access_token_id
                    .to_string();
                Ok(Self::AccessToken {
                    access_token,
                    access_token_id,
                })
            }
            (None, Some(token_file)) => match machine_account_key {
                Some(machine_account_key) => Ok(Self::Oidc {
                    machine_account_key,
                    token_file,
                }),
                None => bail!("Missing machine account key ({MACHINE_ACCOUNT_KEY_VAR_NAME})"),
            },
            (None, None) => bail!("Missing access token"),
        }
    }

    /// The profile used when `--profile` is not given. Access tokens select the profile named
    /// after their id; workload identity logins use the default profile.
    fn default_profile_key(&self) -> String {
        match self {
            Self::AccessToken {
                access_token_id, ..
            } => access_token_id.clone(),
            Self::Oidc { .. } => "default".to_string(),
        }
    }
}

fn get_config_profile(
    server_url: &Option<String>,
    profile: &Option<String>,
    config_file: &Option<PathBuf>,
    default_profile_key: &str,
) -> Result<Option<config::Profile>, color_eyre::Report> {
    let config = config::load_config(config_file.as_deref(), config_file.is_some())?;

    let profile = if let Some(server_url) = server_url {
        let mut p = config::Profile::from_url(server_url)?;
        if p.state_opt_out.is_none()
            && let Some(default) = config.select_profile("default", false)?
        {
            p.state_opt_out = default.state_opt_out;
        }
        Some(p)
    } else {
        let profile_defined = profile.is_some();

        let profile_key = if let Some(profile) = profile {
            profile.to_owned()
        } else {
            default_profile_key.to_owned()
        };

        config.select_profile(&profile_key, profile_defined)?
    };
    Ok(profile)
}

fn get_state_opt_out(profile: &Option<Profile>) -> bool {
    if let Some(profile) = profile
        && let Some(state_opt_out) = &profile.state_opt_out
    {
        return *state_opt_out;
    }

    false
}

#[cfg(test)]
mod tests {
    use super::*;

    const ACCESS_TOKEN: &str = "0.ec2c1d46-6a4b-4751-a310-af9601317f2d.C2IgxjjLF7qSshsbwe8JGcbM075YXw:X8vbvA0bduihIDe/qrzIQQ==";

    #[test]
    fn oidc_requires_the_machine_account_key() {
        let err = Credentials::from_cli(None, Some("/token".into()), None)
            .err()
            .unwrap();
        assert!(err.to_string().contains("BWS_MACHINE_ACCOUNT_KEY"));
    }

    #[test]
    fn access_token_and_oidc_token_file_conflict() {
        let err = Credentials::from_cli(
            Some(ACCESS_TOKEN.into()),
            Some("/token".into()),
            Some("key".into()),
        )
        .err()
        .unwrap();
        assert!(err.to_string().contains("not both"));
    }

    #[test]
    fn missing_credentials_are_rejected() {
        assert!(Credentials::from_cli(None, None, Some("key".into())).is_err());
    }

    #[test]
    fn oidc_uses_the_default_profile() {
        let credentials =
            Credentials::from_cli(None, Some("/token".into()), Some("key".into())).unwrap();
        assert_eq!(credentials.default_profile_key(), "default");
    }

    #[test]
    fn access_token_selects_the_profile_named_after_its_id() {
        let credentials = Credentials::from_cli(Some(ACCESS_TOKEN.into()), None, None).unwrap();
        assert_eq!(
            credentials.default_profile_key(),
            "ec2c1d46-6a4b-4751-a310-af9601317f2d"
        );
    }
}
