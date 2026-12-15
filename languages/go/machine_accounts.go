package sdk

type MachineAccountsInterface interface {
	Create(organizationID, name string) (*MachineAccountResponse, error)
	Get(id string) (*MachineAccountResponse, error)
	List(organizationID string) (*MachineAccountsResponse, error)
	Update(id, organizationID, name string) (*MachineAccountResponse, error)
	Delete(ids []string) (*MachineAccountsDeleteResponse, error)
}

type MachineAccounts struct {
	CommandRunner CommandRunnerInterface
}

func NewMachineAccounts(commandRunner CommandRunnerInterface) *MachineAccounts {
	return &MachineAccounts{CommandRunner: commandRunner}
}

func (m *MachineAccounts) Create(organizationID, name string) (*MachineAccountResponse, error) {
	cmd := Command{MachineAccounts: &MachineAccountsCommand{Create: &MachineAccountCreateRequest{OrganizationID: organizationID, Name: name}}}
	var response MachineAccountResponse
	if err := runCommand(m.CommandRunner, cmd, &response); err != nil {
		return nil, err
	}
	return &response, nil
}

func (m *MachineAccounts) Get(id string) (*MachineAccountResponse, error) {
	cmd := Command{MachineAccounts: &MachineAccountsCommand{Get: &MachineAccountGetRequest{ID: id}}}
	var response MachineAccountResponse
	if err := runCommand(m.CommandRunner, cmd, &response); err != nil {
		return nil, err
	}
	return &response, nil
}

func (m *MachineAccounts) List(organizationID string) (*MachineAccountsResponse, error) {
	cmd := Command{MachineAccounts: &MachineAccountsCommand{List: &MachineAccountsListRequest{OrganizationID: organizationID}}}
	var response MachineAccountsResponse
	if err := runCommand(m.CommandRunner, cmd, &response); err != nil {
		return nil, err
	}
	return &response, nil
}

func (m *MachineAccounts) Update(id, organizationID, name string) (*MachineAccountResponse, error) {
	cmd := Command{MachineAccounts: &MachineAccountsCommand{Update: &MachineAccountPutRequest{ID: id, OrganizationID: organizationID, Name: name}}}
	var response MachineAccountResponse
	if err := runCommand(m.CommandRunner, cmd, &response); err != nil {
		return nil, err
	}
	return &response, nil
}

func (m *MachineAccounts) Delete(ids []string) (*MachineAccountsDeleteResponse, error) {
	cmd := Command{MachineAccounts: &MachineAccountsCommand{Delete: &MachineAccountsDeleteRequest{IDS: ids}}}
	var response MachineAccountsDeleteResponse
	if err := runCommand(m.CommandRunner, cmd, &response); err != nil {
		return nil, err
	}
	return &response, nil
}
