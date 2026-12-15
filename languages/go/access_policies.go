package sdk

import "fmt"

type AccessPoliciesInterface interface {
	// targetType: "project" | "machineAccount" | "secret"
	Get(targetType, targetID string) (*AccessPolicies, error)
	Put(targetType, targetID string, policies AccessPolicies) (*AccessPolicies, error)
	// granteeType: "people" | "machineAccounts" | "projects"
	PotentialGrantees(organizationID, granteeType string) (*PotentialGranteesResponse, error)
}

type AccessPoliciesClient struct {
	CommandRunner CommandRunnerInterface
}

var accessPolicyTargetTypes = map[string]AccessPolicyTargetType{
	"project":        TargetProject,
	"machineAccount": TargetMachineAccount,
	"secret":         TargetSecret,
}

var potentialGranteeTypes = map[string]PotentialGranteeType{
	"people":          GranteePeople,
	"machineAccounts": GranteeMachineAccounts,
	"projects":        GranteeProjects,
}

func accessPolicyTargetType(targetType string) (AccessPolicyTargetType, error) {
	t, ok := accessPolicyTargetTypes[targetType]
	if !ok {
		return "", fmt.Errorf("unsupported access policy target type %q", targetType)
	}
	return t, nil
}

func NewAccessPolicies(commandRunner CommandRunnerInterface) *AccessPoliciesClient {
	return &AccessPoliciesClient{CommandRunner: commandRunner}
}

func (a *AccessPoliciesClient) Get(targetType, targetID string) (*AccessPolicies, error) {
	t, err := accessPolicyTargetType(targetType)
	if err != nil {
		return nil, err
	}
	cmd := Command{AccessPolicies: &AccessPoliciesCommand{Get: &AccessPoliciesGetRequest{TargetType: t, TargetID: targetID}}}
	var response AccessPolicies
	if err := runCommand(a.CommandRunner, cmd, &response); err != nil {
		return nil, err
	}
	return &response, nil
}

func (a *AccessPoliciesClient) Put(targetType, targetID string, policies AccessPolicies) (*AccessPolicies, error) {
	t, err := accessPolicyTargetType(targetType)
	if err != nil {
		return nil, err
	}
	cmd := Command{AccessPolicies: &AccessPoliciesCommand{Put: &AccessPoliciesPutRequest{TargetType: t, TargetID: targetID, Policies: policies}}}
	var response AccessPolicies
	if err := runCommand(a.CommandRunner, cmd, &response); err != nil {
		return nil, err
	}
	return &response, nil
}

func (a *AccessPoliciesClient) PotentialGrantees(organizationID, granteeType string) (*PotentialGranteesResponse, error) {
	g, ok := potentialGranteeTypes[granteeType]
	if !ok {
		return nil, fmt.Errorf("unsupported potential grantee type %q", granteeType)
	}
	cmd := Command{AccessPolicies: &AccessPoliciesCommand{PotentialGrantees: &PotentialGranteesRequest{OrganizationID: organizationID, GranteeType: g}}}
	var response PotentialGranteesResponse
	if err := runCommand(a.CommandRunner, cmd, &response); err != nil {
		return nil, err
	}
	return &response, nil
}
