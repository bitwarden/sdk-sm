package sdk

import "time"

type AccessTokensInterface interface {
	Create(organizationID, machineAccountID, name string, expireAt *time.Time) (*AccessTokenCreateResponse, error)
	List(organizationID, machineAccountID string) (*AccessTokensResponse, error)
	Revoke(machineAccountID string, ids []string) error
}

type AccessTokens struct {
	CommandRunner CommandRunnerInterface
}

func NewAccessTokens(commandRunner CommandRunnerInterface) *AccessTokens {
	return &AccessTokens{CommandRunner: commandRunner}
}

func (a *AccessTokens) Create(organizationID, machineAccountID, name string, expireAt *time.Time) (*AccessTokenCreateResponse, error) {
	cmd := Command{AccessTokens: &AccessTokensCommand{Create: &AccessTokenCreateRequest{
		OrganizationID: organizationID, MachineAccountID: machineAccountID, Name: name, ExpireAt: expireAt,
	}}}
	var response AccessTokenCreateResponse
	if err := runCommand(a.CommandRunner, cmd, &response); err != nil {
		return nil, err
	}
	return &response, nil
}

func (a *AccessTokens) List(organizationID, machineAccountID string) (*AccessTokensResponse, error) {
	cmd := Command{AccessTokens: &AccessTokensCommand{List: &AccessTokensListRequest{OrganizationID: organizationID, MachineAccountID: machineAccountID}}}
	var response AccessTokensResponse
	if err := runCommand(a.CommandRunner, cmd, &response); err != nil {
		return nil, err
	}
	return &response, nil
}

func (a *AccessTokens) Revoke(machineAccountID string, ids []string) error {
	cmd := Command{AccessTokens: &AccessTokensCommand{Revoke: &AccessTokensRevokeRequest{MachineAccountID: machineAccountID, IDS: ids}}}
	var response AccessTokensRevokeResponse
	return runCommand(a.CommandRunner, cmd, &response)
}
