#[cfg(feature = "secrets")]
use bitwarden::secrets_manager::{ClientSettings, SecretsManagerClient};

#[cfg(feature = "member")]
use crate::command::{AccessPoliciesCommand, AccessTokensCommand, MachineAccountsCommand};
#[cfg(feature = "secrets")]
use crate::command::{GeneratorsCommand, ProjectsCommand, SecretsCommand};
#[cfg(feature = "secrets")]
use crate::response::ResponseIntoStringNotFound;
use crate::{
    command::Command,
    response::{Response, ResponseIntoString},
};

/// The serde error is dropped because it can quote the offending value, which may be a credential.
fn parse_command(value: serde_json::Value) -> Result<Command, String> {
    serde_json::from_value(value).map_err(|_| "Invalid command value".to_string())
}

pub struct Client(SecretsManagerClient);

impl Client {
    pub fn new(settings_input: Option<String>) -> Self {
        let settings = Self::parse_settings(settings_input);
        Self(SecretsManagerClient::new(settings))
    }

    pub async fn run_command(&self, input_str: &str) -> String {
        const SUBCOMMANDS_TO_CLEAN: &[&str] = &["Secrets"];
        let mut cmd_value: serde_json::Value = match serde_json::from_str(input_str) {
            Ok(cmd) => cmd,
            Err(e) => {
                return Response::error(format!("Invalid command string: {}", e)).into_string();
            }
        };

        if let Some(cmd_value_map) = cmd_value.as_object_mut() {
            cmd_value_map.retain(|_, v| !v.is_null());

            for &subcommand in SUBCOMMANDS_TO_CLEAN {
                if let Some(cmd_value_secrets) = cmd_value_map
                    .get_mut(subcommand)
                    .and_then(|v| v.as_object_mut())
                {
                    cmd_value_secrets.retain(|_, v| !v.is_null());
                }
            }
        }

        let cmd = match parse_command(cmd_value) {
            Ok(cmd) => cmd,
            Err(message) => return Response::error(message).into_string(),
        };

        let client = &self.0;

        match cmd {
            #[cfg(feature = "secrets")]
            Command::LoginAccessToken(req) => {
                client.auth().login_access_token(&req).await.into_string()
            }

            #[cfg(feature = "member")]
            Command::LoginMember(req) => client.login_member(&req).await.into_string(),

            #[cfg(feature = "secrets")]
            Command::Secrets(cmd) => match cmd {
                SecretsCommand::Get(req) => client
                    .secrets()
                    .get(&req)
                    .await
                    .into_string_not_found(|e| e.is_not_found()),
                SecretsCommand::GetByIds(req) => client
                    .secrets()
                    .get_by_ids(req)
                    .await
                    .into_string_not_found(|e| e.is_not_found()),
                SecretsCommand::Create(req) => client
                    .secrets()
                    .create(&req)
                    .await
                    .into_string_not_found(|e| e.is_not_found()),
                SecretsCommand::List(req) => client
                    .secrets()
                    .list(&req)
                    .await
                    .into_string_not_found(|e| e.is_not_found()),
                SecretsCommand::Update(req) => client
                    .secrets()
                    .update(&req)
                    .await
                    .into_string_not_found(|e| e.is_not_found()),
                SecretsCommand::Delete(req) => client
                    .secrets()
                    .delete(req)
                    .await
                    .into_string_not_found(|e| e.is_not_found()),
                SecretsCommand::Sync(req) => client
                    .secrets()
                    .sync(&req)
                    .await
                    .into_string_not_found(|e| e.is_not_found()),
            },

            #[cfg(feature = "secrets")]
            Command::Projects(cmd) => match cmd {
                ProjectsCommand::Get(req) => client
                    .projects()
                    .get(&req)
                    .await
                    .into_string_not_found(|e| e.is_not_found()),
                ProjectsCommand::Create(req) => client
                    .projects()
                    .create(&req)
                    .await
                    .into_string_not_found(|e| e.is_not_found()),
                ProjectsCommand::List(req) => client
                    .projects()
                    .list(&req)
                    .await
                    .into_string_not_found(|e| e.is_not_found()),
                ProjectsCommand::Update(req) => client
                    .projects()
                    .update(&req)
                    .await
                    .into_string_not_found(|e| e.is_not_found()),
                ProjectsCommand::Delete(req) => client
                    .projects()
                    .delete(req)
                    .await
                    .into_string_not_found(|e| e.is_not_found()),
            },

            #[cfg(feature = "secrets")]
            Command::Generators(cmd) => match cmd {
                GeneratorsCommand::GeneratePassword(req) => {
                    client.generator().password(req).into_string()
                }
            },

            #[cfg(feature = "member")]
            Command::MachineAccounts(cmd) => match cmd {
                MachineAccountsCommand::Get(req) => client
                    .machine_accounts()
                    .get(&req)
                    .await
                    .into_string_not_found(|e| e.is_not_found()),
                MachineAccountsCommand::Create(req) => client
                    .machine_accounts()
                    .create(&req)
                    .await
                    .into_string_not_found(|e| e.is_not_found()),
                MachineAccountsCommand::List(req) => client
                    .machine_accounts()
                    .list(&req)
                    .await
                    .into_string_not_found(|e| e.is_not_found()),
                MachineAccountsCommand::Update(req) => client
                    .machine_accounts()
                    .update(&req)
                    .await
                    .into_string_not_found(|e| e.is_not_found()),
                MachineAccountsCommand::Delete(req) => client
                    .machine_accounts()
                    .delete(req)
                    .await
                    .into_string_not_found(|e| e.is_not_found()),
            },

            #[cfg(feature = "member")]
            Command::AccessTokens(cmd) => match cmd {
                AccessTokensCommand::Create(req) => client
                    .access_tokens()
                    .create(&req)
                    .await
                    .into_string_not_found(|e| e.is_not_found()),
                AccessTokensCommand::List(req) => client
                    .access_tokens()
                    .list(&req)
                    .await
                    .into_string_not_found(|e| e.is_not_found()),
                AccessTokensCommand::Revoke(req) => client
                    .access_tokens()
                    .revoke(&req)
                    .await
                    .into_string_not_found(|e| e.is_not_found()),
            },

            #[cfg(feature = "member")]
            Command::AccessPolicies(cmd) => match cmd {
                AccessPoliciesCommand::Get(req) => client
                    .access_policies()
                    .get(&req)
                    .await
                    .into_string_not_found(|e| e.is_not_found()),
                AccessPoliciesCommand::Put(req) => client
                    .access_policies()
                    .put(&req)
                    .await
                    .into_string_not_found(|e| e.is_not_found()),
                AccessPoliciesCommand::PotentialGrantees(req) => client
                    .access_policies()
                    .potential_grantees(&req)
                    .await
                    .into_string_not_found(|e| e.is_not_found()),
            },

            #[cfg(debug_assertions)]
            Command::Debug(cmd) => {
                use bitwarden::error::Error;

                use crate::command::DebugCommand;

                match cmd {
                    DebugCommand::CancellationTest { duration_millis } => {
                        use tokio::time::sleep;
                        let duration = std::time::Duration::from_millis(duration_millis);
                        sleep(duration).await;
                        println!("After wait #1");
                        sleep(duration).await;
                        println!("After wait #2");
                        sleep(duration).await;
                        println!("After wait #3");
                        Ok::<i32, Error>(42).into_string()
                    }
                    DebugCommand::ErrorTest {} => {
                        use bitwarden::error::Error;

                        Err::<i32, Error>(Error::Internal(std::borrow::Cow::Borrowed(
                            "This is an error.",
                        )))
                        .into_string()
                    }
                }
            }
        }
    }

    fn parse_settings(settings_input: Option<String>) -> Option<ClientSettings> {
        if let Some(input) = settings_input.as_ref() {
            match serde_json::from_str(input) {
                Ok(settings) => return Some(settings),
                Err(e) => {
                    log::error!("Failed to parse settings: {}", e);
                }
            }
        }
        None
    }
}

#[cfg(all(test, feature = "member"))]
mod tests {
    use serde_json::json;

    use super::parse_command;

    #[test]
    fn mistyped_unlock_field_is_not_echoed() {
        let secret = "hunter2-super-secret";
        let err = parse_command(json!({
            "loginMember": {
                "clientId": "user.x",
                "clientSecret": "s",
                "unlock": { "masterPassword": { "password": { "value": secret } } }
            }
        }))
        .unwrap_err();

        assert!(!err.contains(secret));
        assert_eq!(err, "Invalid command value");
    }
}
