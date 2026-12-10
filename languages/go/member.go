package sdk

import "errors"

// MemberUnlockOptions selects how the user key is unlocked after member sign-in.
// Exactly one mode must be set.
type MemberUnlockOptions struct {
	MasterPassword *string
	// UseKeyConnector selects Key Connector unlock with the organization's Key Connector URL,
	// which Identity returns when the sm-1269-api-key-decryption-options flag is on.
	UseKeyConnector bool
	// KeyConnectorURL is the expected Key Connector URL and also selects Key Connector unlock.
	// Sign-in fails if it differs from the URL Identity returns. Servers without the flag don't
	// return a URL, so it's required there.
	KeyConnectorURL string
}

func (o MemberUnlockOptions) toMemberUnlock() (MemberUnlock, error) {
	modes := 0
	var unlock MemberUnlock
	if o.MasterPassword != nil {
		modes++
		unlock.MasterPassword = &MasterPassword{Password: *o.MasterPassword}
	}
	if o.UseKeyConnector || o.KeyConnectorURL != "" {
		modes++
		unlock.KeyConnector = &KeyConnector{}
		if o.KeyConnectorURL != "" {
			url := o.KeyConnectorURL
			unlock.KeyConnector.KeyConnectorURL = &url
		}
	}
	if modes != 1 {
		return unlock, errors.New("exactly one unlock mode must be set")
	}
	return unlock, nil
}

func (c *BitwardenClient) MemberLogin(clientID, clientSecret string, unlock MemberUnlockOptions) (*MemberLoginResponse, error) {
	u, err := unlock.toMemberUnlock()
	if err != nil {
		return nil, err
	}
	command := Command{LoginMember: &MemberLoginRequest{ClientID: clientID, ClientSecret: clientSecret, Unlock: u}}
	var response MemberLoginResponse
	if err := runCommand(c.commandRunner, command, &response); err != nil {
		return nil, err
	}
	return &response, nil
}

func runCommand(runner CommandRunnerInterface, command Command, target interface{}) error {
	responseStr, err := runner.RunCommand(command)
	if err != nil {
		return err
	}
	return checkSuccessAndError(responseStr, target)
}
