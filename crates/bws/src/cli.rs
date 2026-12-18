use std::path::PathBuf;

use bitwarden_cli::Color;
use clap::{
    ArgGroup, CommandFactory, FromArgMatches, Parser, Subcommand, ValueEnum, builder::ValueParser,
    parser::ValueSource,
};
use clap_complete::Shell;
use uuid::Uuid;

pub(crate) const ACCESS_TOKEN_KEY_VAR_NAME: &str = "BWS_ACCESS_TOKEN";
pub(crate) const MACHINE_ACCOUNT_KEY_VAR_NAME: &str = "BWS_MACHINE_ACCOUNT_KEY";
pub(crate) const OIDC_TOKEN_FILE_VAR_NAME: &str = "BWS_OIDC_TOKEN_FILE";
pub(crate) const CONFIG_FILE_KEY_VAR_NAME: &str = "BWS_CONFIG_FILE";
pub(crate) const PROFILE_KEY_VAR_NAME: &str = "BWS_PROFILE";
pub(crate) const SERVER_URL_KEY_VAR_NAME: &str = "BWS_SERVER_URL";
pub(crate) const UUIDS_AS_KEYNAMES_VAR_NAME: &str = "BWS_UUIDS_AS_KEYNAMES";

pub(crate) const DEFAULT_CONFIG_FILENAME: &str = "config";
pub(crate) const DEFAULT_CONFIG_DIRECTORY: &str = ".config/bws";

#[expect(non_camel_case_types)]
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum, Debug)]
pub(crate) enum ProfileKey {
    server_base,
    server_api,
    server_identity,
    state_dir,
    state_opt_out,
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum, Debug)]
#[expect(clippy::upper_case_acronyms)]
pub(crate) enum Output {
    JSON,
    YAML,
    Env,
    Table,
    TSV,
    None,
}

#[derive(Parser, Debug)]
#[command(name = "bws", version, about = "Bitwarden Secrets CLI", long_about = None)]
pub(crate) struct Cli {
    // Optional as a workaround for https://github.com/clap-rs/clap/issues/3572
    #[command(subcommand)]
    pub(crate) command: Option<Commands>,

    #[arg(short = 'o', long, global = true, value_enum, default_value_t = Output::JSON, help="Output format")]
    pub(crate) output: Output,

    #[arg(short = 'c', long, global = true, value_enum, default_value_t = Color::Auto, help="Use colors in the output")]
    pub(crate) color: Color,

    #[arg(short = 't', long, global = true, env = ACCESS_TOKEN_KEY_VAR_NAME, hide_env_values = true, help="Specify access token for the service account")]
    pub(crate) access_token: Option<String>,

    #[arg(
        long,
        global = true,
        env = OIDC_TOKEN_FILE_VAR_NAME,
        value_name = "PATH",
        help = "Log in with a workload identity token read from this file (for example a projected Kubernetes service account token). Requires the machine account key in BWS_MACHINE_ACCOUNT_KEY"
    )]
    pub(crate) oidc_token_file: Option<PathBuf>,

    // Hidden on purpose: set the key through the environment so that it does not show up in
    // process listings or shell history.
    #[arg(long, global = true, env = MACHINE_ACCOUNT_KEY_VAR_NAME, hide_env_values = true, hide = true)]
    pub(crate) machine_account_key: Option<String>,

    #[arg(
        short = 'f',
        long,
        global = true,
        env = CONFIG_FILE_KEY_VAR_NAME,
        help = format!("[default: ~/{}/{}] Config file to use", DEFAULT_CONFIG_DIRECTORY, DEFAULT_CONFIG_FILENAME)
    )]
    pub(crate) config_file: Option<PathBuf>,

    #[arg(short = 'p', long, global = true, env = PROFILE_KEY_VAR_NAME, help="Profile to use from the config file")]
    pub(crate) profile: Option<String>,

    #[arg(short = 'u', long, global = true, env = SERVER_URL_KEY_VAR_NAME, help="Override the server URL from the config file", value_parser = ValueParser::new(url_parser) )]
    pub(crate) server_url: Option<String>,
}

/// Parse the command line, refusing the machine account key when it was given as a command-line
/// value. Command-line arguments are visible in process listings and shell history, so the key is
/// only accepted through `BWS_MACHINE_ACCOUNT_KEY`.
pub(crate) fn parse_cli() -> Cli {
    parse_cli_from(std::env::args_os()).unwrap_or_else(|e| e.exit())
}

pub(crate) fn parse_cli_from<I, T>(args: I) -> Result<Cli, clap::Error>
where
    I: IntoIterator<Item = T>,
    T: Into<std::ffi::OsString> + Clone,
{
    let mut matches = Cli::command().try_get_matches_from(args)?;
    if matches.value_source("machine_account_key") == Some(ValueSource::CommandLine) {
        return Err(Cli::command().error(
            clap::error::ErrorKind::ValueValidation,
            format!(
                "the machine account key must not be passed on the command line (it would be \
                 visible in process listings and shell history); set {MACHINE_ACCOUNT_KEY_VAR_NAME} \
                 instead"
            ),
        ));
    }
    Cli::from_arg_matches_mut(&mut matches)
}

fn url_parser(value: &str) -> Result<String, String> {
    if value.starts_with("http://") || value.starts_with("https://") {
        Ok(value.trim_end_matches('/').into())
    } else {
        Err(format!("'{value}' is not a valid URL"))
    }
}

#[derive(Subcommand, Debug)]
pub(crate) enum Commands {
    #[command(long_about = "Configure the CLI", arg_required_else_help(true))]
    Config {
        name: Option<ProfileKey>,
        value: Option<String>,

        #[arg(short = 'd', long)]
        delete: bool,
    },

    #[command(long_about = "Generate shell completion files")]
    Completions { shell: Option<Shell> },

    #[command(long_about = "Commands available on Projects")]
    Project {
        #[command(subcommand)]
        cmd: ProjectCommand,
    },
    #[command(long_about = "Commands available on Secrets")]
    Secret {
        #[command(subcommand)]
        cmd: SecretCommand,
    },
    #[command(long_about = "Run a command with secrets injected")]
    Run {
        #[arg(help = "The command to run")]
        command: Vec<String>,
        #[arg(long, help = "The shell to use")]
        shell: Option<String>,
        #[arg(
            long,
            help = "Don't inherit environment variables from the current shell"
        )]
        no_inherit_env: bool,
        #[arg(long, help = "The ID of the project to use")]
        project_id: Option<Uuid>,
        #[arg(
            long,
            global = true,
            env = UUIDS_AS_KEYNAMES_VAR_NAME,
            help = "Use the secret UUID (in its POSIX form) instead of the key name for the environment variable"
        )]
        uuids_as_keynames: bool,
    },
}

#[derive(Subcommand, Debug)]
pub(crate) enum SecretCommand {
    Create {
        key: String,
        value: String,

        #[arg(help = "The ID of the project this secret will be added to")]
        project_id: Uuid,

        #[arg(long, help = "An optional note to add to the secret")]
        note: Option<String>,
    },
    Delete {
        secret_ids: Vec<Uuid>,
    },
    #[clap(group = ArgGroup::new("edit_field").required(true).multiple(true))]
    Edit {
        secret_id: Uuid,
        #[arg(long, group = "edit_field")]
        key: Option<String>,
        #[arg(long, group = "edit_field")]
        value: Option<String>,
        #[arg(long, group = "edit_field")]
        note: Option<String>,
        #[arg(long, group = "edit_field")]
        project_id: Option<Uuid>,
    },
    Get {
        secret_id: Uuid,
    },
    List {
        project_id: Option<Uuid>,
    },
}

#[derive(Subcommand, Debug)]
pub(crate) enum ProjectCommand {
    Create {
        name: String,
    },
    Delete {
        project_ids: Vec<Uuid>,
    },
    Edit {
        project_id: Uuid,
        #[arg(long, group = "edit_field")]
        name: String,
    },
    Get {
        project_id: Uuid,
    },
    List,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn machine_account_key_on_command_line_is_rejected() {
        let err = parse_cli_from(["bws", "--machine-account-key", "secret", "project", "list"])
            .err()
            .expect("must be rejected");
        let msg = err.to_string();
        assert!(msg.contains(MACHINE_ACCOUNT_KEY_VAR_NAME));
        assert!(!msg.contains("secret"));
    }

    #[test]
    fn machine_account_key_equals_form_is_rejected() {
        assert!(
            parse_cli_from(["bws", "--machine-account-key=secret", "project", "list"]).is_err()
        );
    }

    #[test]
    fn command_line_without_key_parses() {
        let cli =
            parse_cli_from(["bws", "--oidc-token-file", "/tmp/t", "project", "list"]).unwrap();
        assert!(cli.machine_account_key.is_none());
    }
}
