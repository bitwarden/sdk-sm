package sdk

import (
	_ "embed"
	"encoding/json"
	"strings"

	"github.com/bitwarden/sdk-go/v2/internal/cinterface"
)

type BitwardenClientInterface interface {
	AccessTokenLogin(accessToken string, stateFile *string) error
	Projects() ProjectsInterface
	Secrets() SecretsInterface
	Generators() GeneratorsInterface
	Close()
}

// MemberClientInterface is kept separate from BitwardenClientInterface so that adding member
// features doesn't break existing implementations of that interface. *BitwardenClient
// implements both; type-assert the value returned by NewBitwardenClient to use it.
type MemberClientInterface interface {
	BitwardenClientInterface
	MemberLogin(clientID, clientSecret string, unlock MemberUnlockOptions) (*MemberLoginResponse, error)
	MachineAccounts() MachineAccountsInterface
	AccessTokens() AccessTokensInterface
	AccessPolicies() AccessPoliciesInterface
}

var _ MemberClientInterface = (*BitwardenClient)(nil)

// The release workflow bumps .version and copies it into sdk-go, so the embedded value is the
// released sdk-go version.
//
//go:embed .version
var sdkVersion string

type BitwardenClient struct {
	client          cinterface.ClientPointer
	lib             cinterface.BitwardenLibrary
	commandRunner   CommandRunnerInterface
	projects        ProjectsInterface
	secrets         SecretsInterface
	generators      GeneratorsInterface
	machineAccounts MachineAccountsInterface
	accessTokens    AccessTokensInterface
	accessPolicies  AccessPoliciesInterface
}

func NewBitwardenClient(apiURL *string, identityURL *string) (BitwardenClientInterface, error) {
	clientSettings := newClientSettings(apiURL, identityURL)

	settingsJSON, err := json.Marshal(clientSettings)
	if err != nil {
		return nil, err
	}

	lib := cinterface.NewBitwardenLibrary()
	client, err := lib.Init(string(settingsJSON))
	if err != nil {
		return nil, err
	}
	runner := NewCommandRunner(client, lib)

	return &BitwardenClient{
		lib:             lib,
		client:          client,
		commandRunner:   runner,
		projects:        NewProjects(runner),
		secrets:         NewSecrets(runner),
		generators:      NewGenerators(runner),
		machineAccounts: NewMachineAccounts(runner),
		accessTokens:    NewAccessTokens(runner),
		accessPolicies:  NewAccessPolicies(runner),
	}, nil
}

func (c *BitwardenClient) AccessTokenLogin(accessToken string, stateFile *string) error {
	req := AccessTokenLoginRequest{AccessToken: accessToken, StateFile: stateFile}
	command := Command{LoginAccessToken: &req}

	responseStr, err := c.commandRunner.RunCommand(command)
	if err != nil {
		return err
	}

	var response AccessTokenLoginResponse
	return checkSuccessAndError(responseStr, &response)
}

func (c *BitwardenClient) Projects() ProjectsInterface {
	return c.projects
}

func (c *BitwardenClient) Secrets() SecretsInterface {
	return c.secrets
}

func (c *BitwardenClient) Generators() GeneratorsInterface {
	return c.generators
}

func (c *BitwardenClient) MachineAccounts() MachineAccountsInterface {
	return c.machineAccounts
}

func (c *BitwardenClient) AccessTokens() AccessTokensInterface {
	return c.accessTokens
}

func (c *BitwardenClient) AccessPolicies() AccessPoliciesInterface {
	return c.accessPolicies
}

func (c *BitwardenClient) Close() {
	c.lib.FreeMem(c.client)
}

// Identity requires Bitwarden-Client-Version for member sign-in and, for accounts with V2
// encryption, compares it to the minimum it accepts from SDK clients (Device-Type: SDK).
func newClientSettings(apiURL *string, identityURL *string) ClientSettings {
	deviceType := DeviceType("SDK")
	userAgent := "Bitwarden GOLANG-SDK"
	version := strings.TrimSpace(sdkVersion)
	return ClientSettings{
		APIURL:                 apiURL,
		IdentityURL:            identityURL,
		UserAgent:              &userAgent,
		DeviceType:             &deviceType,
		BitwardenClientVersion: &version,
	}
}
