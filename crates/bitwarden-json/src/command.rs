#[cfg(feature = "member")]
use bitwarden::secrets_manager::{
    access_policies::{
        AccessPoliciesGetRequest, AccessPoliciesPutRequest, PotentialGranteesRequest,
    },
    access_tokens::{AccessTokenCreateRequest, AccessTokensListRequest, AccessTokensRevokeRequest},
    client::MemberLoginRequest,
    machine_accounts::{
        MachineAccountCreateRequest, MachineAccountGetRequest, MachineAccountPutRequest,
        MachineAccountsDeleteRequest, MachineAccountsListRequest,
    },
};
#[cfg(feature = "secrets")]
use bitwarden::{
    generators::PasswordGeneratorRequest,
    secrets_manager::{
        AccessTokenLoginRequest,
        projects::{
            ProjectCreateRequest, ProjectGetRequest, ProjectPutRequest, ProjectsDeleteRequest,
            ProjectsListRequest,
        },
        secrets::{
            SecretCreateRequest, SecretGetRequest, SecretIdentifiersRequest, SecretPutRequest,
            SecretsDeleteRequest, SecretsGetRequest, SecretsSyncRequest,
        },
    },
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, JsonSchema, Debug)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub enum Command {
    #[cfg(feature = "secrets")]
    /// Login with Secrets Manager Access Token
    ///
    /// This command is for initiating an authentication handshake with Bitwarden.
    ///
    /// Returns: [AccessTokenLoginResponse](bitwarden::secrets_manager::AccessTokenLoginResponse)
    LoginAccessToken(AccessTokenLoginRequest),

    #[cfg(feature = "member")]
    /// Login with an organization member's personal API key and unlock the account
    ///
    /// Loads the keys of every organization the member belongs to.
    ///
    /// Returns: [MemberLoginResponse](bitwarden::secrets_manager::client::MemberLoginResponse)
    LoginMember(MemberLoginRequest),

    #[cfg(feature = "secrets")]
    Secrets(SecretsCommand),
    #[cfg(feature = "secrets")]
    Projects(ProjectsCommand),
    #[cfg(feature = "secrets")]
    Generators(GeneratorsCommand),
    #[cfg(feature = "member")]
    MachineAccounts(MachineAccountsCommand),
    #[cfg(feature = "member")]
    AccessTokens(AccessTokensCommand),
    #[cfg(feature = "member")]
    AccessPolicies(AccessPoliciesCommand),
    #[cfg(debug_assertions)]
    Debug(DebugCommand),
}

#[cfg(feature = "secrets")]
#[derive(Serialize, Deserialize, JsonSchema, Debug)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub enum SecretsCommand {
    /// * Requires Authentication
    /// * Requires using an Access Token for login or calling Sync at least once
    ///
    ///  Retrieve a secret by the provided identifier
    ///
    /// Returns: [SecretResponse](bitwarden::secrets_manager::secrets::SecretResponse)
    Get(SecretGetRequest),

    /// * Requires Authentication
    /// * Requires using an Access Token for login or calling Sync at least once
    ///
    /// Retrieve secrets by the provided identifiers
    ///
    /// Returns: [SecretsResponse](bitwarden::secrets_manager::secrets::SecretsResponse)
    GetByIds(SecretsGetRequest),

    /// * Requires Authentication
    /// * Requires using an Access Token for login or calling Sync at least once
    ///
    /// Creates a new secret in the provided organization using the given data
    ///
    /// Returns: [SecretResponse](bitwarden::secrets_manager::secrets::SecretResponse)
    Create(SecretCreateRequest),

    /// * Requires Authentication
    /// * Requires using an Access Token for login or calling Sync at least once
    ///
    /// Lists all secret identifiers of the given organization, to then retrieve each secret, use
    /// `CreateSecret`
    ///
    /// Returns: [SecretIdentifiersResponse](bitwarden::secrets_manager::secrets::SecretIdentifiersResponse)
    List(SecretIdentifiersRequest),

    /// * Requires Authentication
    /// * Requires using an Access Token for login or calling Sync at least once
    ///
    /// Updates an existing secret with the provided ID using the given data
    ///
    /// Returns: [SecretResponse](bitwarden::secrets_manager::secrets::SecretResponse)
    Update(SecretPutRequest),

    /// * Requires Authentication
    /// * Requires using an Access Token for login or calling Sync at least once
    ///
    /// Deletes all the secrets whose IDs match the provided ones
    ///
    /// Returns: [SecretsDeleteResponse](bitwarden::secrets_manager::secrets::SecretsDeleteResponse)
    Delete(SecretsDeleteRequest),

    /// * Requires Authentication
    /// * Requires using an Access Token for login
    ///
    /// Retrieve the secrets accessible by the authenticated machine account
    /// Optionally, provide the last synced date to assess whether any changes have occurred
    /// If changes are detected, retrieves all the secrets accessible by the authenticated machine
    /// account
    ///
    /// Returns: [SecretsSyncResponse](bitwarden::secrets_manager::secrets::SecretsSyncResponse)
    Sync(SecretsSyncRequest),
}

#[cfg(feature = "secrets")]
#[derive(Serialize, Deserialize, JsonSchema, Debug)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub enum ProjectsCommand {
    /// * Requires Authentication
    /// * Requires using an Access Token for login or calling Sync at least once
    ///
    /// Retrieve a project by the provided identifier
    ///
    /// Returns: [ProjectResponse](bitwarden::secrets_manager::projects::ProjectResponse)
    Get(ProjectGetRequest),

    /// * Requires Authentication
    /// * Requires using an Access Token for login or calling Sync at least once
    ///
    /// Creates a new project in the provided organization using the given data
    ///
    /// Returns: [ProjectResponse](bitwarden::secrets_manager::projects::ProjectResponse)
    Create(ProjectCreateRequest),

    /// * Requires Authentication
    /// * Requires using an Access Token for login or calling Sync at least once
    ///
    /// Lists all projects of the given organization
    ///
    /// Returns: [ProjectsResponse](bitwarden::secrets_manager::projects::ProjectsResponse)
    List(ProjectsListRequest),

    /// * Requires Authentication
    /// * Requires using an Access Token for login or calling Sync at least once
    ///
    /// Updates an existing project with the provided ID using the given data
    ///
    /// Returns: [ProjectResponse](bitwarden::secrets_manager::projects::ProjectResponse)
    Update(ProjectPutRequest),

    /// * Requires Authentication
    /// * Requires using an Access Token for login or calling Sync at least once
    ///
    /// Deletes all the projects whose IDs match the provided ones
    ///
    /// Returns: [ProjectsDeleteResponse](bitwarden::secrets_manager::projects::ProjectsDeleteResponse)
    Delete(ProjectsDeleteRequest),
}

#[cfg(feature = "secrets")]
#[derive(Serialize, Deserialize, JsonSchema, Debug)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub enum GeneratorsCommand {
    /// Generate a password
    ///
    /// Returns: [String]
    GeneratePassword(PasswordGeneratorRequest),
}

#[cfg(feature = "member")]
#[derive(Serialize, Deserialize, JsonSchema, Debug)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub enum MachineAccountsCommand {
    /// * Requires member login
    ///
    /// Retrieve a machine account by the provided identifier
    ///
    /// Returns: [MachineAccountResponse](bitwarden::secrets_manager::machine_accounts::MachineAccountResponse)
    Get(MachineAccountGetRequest),

    /// * Requires member login
    ///
    /// Creates a new machine account in the provided organization
    ///
    /// Returns: [MachineAccountResponse](bitwarden::secrets_manager::machine_accounts::MachineAccountResponse)
    Create(MachineAccountCreateRequest),

    /// * Requires member login
    ///
    /// Lists all machine accounts of the given organization
    ///
    /// Returns: [MachineAccountsResponse](bitwarden::secrets_manager::machine_accounts::MachineAccountsResponse)
    List(MachineAccountsListRequest),

    /// * Requires member login
    ///
    /// Renames an existing machine account
    ///
    /// Returns: [MachineAccountResponse](bitwarden::secrets_manager::machine_accounts::MachineAccountResponse)
    Update(MachineAccountPutRequest),

    /// * Requires member login
    ///
    /// Deletes all the machine accounts whose IDs match the provided ones
    ///
    /// Returns: [MachineAccountsDeleteResponse](bitwarden::secrets_manager::machine_accounts::MachineAccountsDeleteResponse)
    Delete(MachineAccountsDeleteRequest),
}

#[cfg(feature = "member")]
#[derive(Serialize, Deserialize, JsonSchema, Debug)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub enum AccessTokensCommand {
    /// * Requires member login
    ///
    /// Creates an access token for a machine account. The token value is only returned here.
    ///
    /// Returns: [AccessTokenCreateResponse](bitwarden::secrets_manager::access_tokens::AccessTokenCreateResponse)
    Create(AccessTokenCreateRequest),

    /// * Requires member login
    ///
    /// Lists the access tokens of a machine account, without their values
    ///
    /// Returns: [AccessTokensResponse](bitwarden::secrets_manager::access_tokens::AccessTokensResponse)
    List(AccessTokensListRequest),

    /// * Requires member login
    ///
    /// Revokes the access tokens whose IDs match the provided ones
    ///
    /// Returns: [AccessTokensRevokeResponse](bitwarden::secrets_manager::access_tokens::AccessTokensRevokeResponse)
    Revoke(AccessTokensRevokeRequest),
}

#[cfg(feature = "member")]
#[derive(Serialize, Deserialize, JsonSchema, Debug)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub enum AccessPoliciesCommand {
    /// * Requires member login
    ///
    /// Retrieve the access policies of a project, machine account or secret
    ///
    /// Returns: [AccessPolicies](bitwarden::secrets_manager::access_policies::AccessPolicies)
    Get(AccessPoliciesGetRequest),

    /// * Requires member login
    ///
    /// Replaces the access policies of the grantee kinds that are set in the request
    ///
    /// Returns: [AccessPolicies](bitwarden::secrets_manager::access_policies::AccessPolicies)
    Put(AccessPoliciesPutRequest),

    /// * Requires member login
    ///
    /// Lists the people, machine accounts or projects that can be granted access
    ///
    /// Returns: [PotentialGranteesResponse](bitwarden::secrets_manager::access_policies::PotentialGranteesResponse)
    PotentialGrantees(PotentialGranteesRequest),
}

#[cfg(debug_assertions)]
#[derive(Serialize, Deserialize, JsonSchema, Debug)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub enum DebugCommand {
    CancellationTest { duration_millis: u64 },
    ErrorTest {},
}

#[cfg(all(test, feature = "member"))]
mod tests {
    use super::*;

    #[test]
    fn parses_login_member() {
        let cmd: Command = serde_json::from_str(
            r#"{"loginMember":{"clientId":"user.x","clientSecret":"s","unlock":{"masterPassword":{"password":"p"}}}}"#,
        )
        .expect("valid loginMember command");
        assert!(matches!(cmd, Command::LoginMember(_)));
    }

    #[test]
    fn parses_access_policies_put() {
        let cmd: Command = serde_json::from_str(
            r#"{"accessPolicies":{"put":{"targetType":"targetProject","targetId":"00000000-0000-0000-0000-000000000001","policies":{"users":[{"granteeId":"00000000-0000-0000-0000-000000000002","read":true,"write":false}],"groups":[],"machineAccounts":[]}}}}"#,
        )
        .expect("valid accessPolicies put command");
        assert!(matches!(
            cmd,
            Command::AccessPolicies(AccessPoliciesCommand::Put(_))
        ));
    }
}
