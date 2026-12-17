package sdk

// OidcClientInterface authenticates with a machine account decrypt-only key and a
// workload identity (OIDC) token, for example a projected Kubernetes service account token.
type OidcClientInterface interface {
	// LoginOidc logs in with the decrypt-only key and the path of the file holding the
	// workload identity token. The file is re-read on every login and renewal, so rotated
	// tokens are picked up. The session is kept in memory only.
	LoginOidc(decryptKey string, oidcTokenFile string) error
}

type OidcClient struct {
	CommandRunner CommandRunnerInterface
}

func NewOidcClient(commandRunner CommandRunnerInterface) *OidcClient {
	return &OidcClient{CommandRunner: commandRunner}
}

func (o *OidcClient) LoginOidc(decryptKey string, oidcTokenFile string) error {
	command := Command{
		LoginOidc: &LoginOidcRequest{
			DecryptKey:    decryptKey,
			OidcTokenFile: oidcTokenFile,
		},
	}

	responseStr, err := o.CommandRunner.RunCommand(command)
	if err != nil {
		return err
	}

	var response LoginOidcResponse
	return checkSuccessAndError(responseStr, &response)
}
