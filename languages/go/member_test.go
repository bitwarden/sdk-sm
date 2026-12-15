package sdk

import (
	"encoding/json"
	"testing"
)

func TestMemberUnlockKeyConnectorSendsURL(t *testing.T) {
	unlock, err := MemberUnlockOptions{KeyConnectorURL: "https://kc.example.com"}.toMemberUnlock()
	if err != nil {
		t.Fatal(err)
	}
	if unlock.KeyConnector == nil || unlock.KeyConnector.KeyConnectorURL == nil ||
		*unlock.KeyConnector.KeyConnectorURL != "https://kc.example.com" {
		t.Fatalf("expected the Key Connector URL to be sent, got %+v", unlock.KeyConnector)
	}
}

func TestMemberUnlockUseKeyConnectorSendsNoURL(t *testing.T) {
	unlock, err := MemberUnlockOptions{UseKeyConnector: true}.toMemberUnlock()
	if err != nil {
		t.Fatal(err)
	}
	b, err := json.Marshal(unlock)
	if err != nil {
		t.Fatal(err)
	}
	if string(b) != `{"keyConnector":{}}` {
		t.Fatalf("unexpected JSON %s", b)
	}
}

func TestMemberUnlockRequiresExactlyOneMode(t *testing.T) {
	password := "p"
	for name, opts := range map[string]MemberUnlockOptions{
		"none":                           {},
		"two":                            {MasterPassword: &password, KeyConnectorURL: "https://kc.example.com"},
		"password and use key connector": {MasterPassword: &password, UseKeyConnector: true},
	} {
		if _, err := opts.toMemberUnlock(); err == nil {
			t.Errorf("%s: expected an error", name)
		}
	}
}

func TestAccessPolicyTypesMapToGeneratedConstants(t *testing.T) {
	if got, err := accessPolicyTargetType("machineAccount"); err != nil || got != TargetMachineAccount {
		t.Fatalf("got %q, %v", got, err)
	}
	if _, err := accessPolicyTargetType("folder"); err == nil {
		t.Fatal("expected an error for an unknown target type")
	}
	if potentialGranteeTypes["people"] != GranteePeople {
		t.Fatal("people should map to GranteePeople")
	}
}

func TestEmptyAccessPolicyListsAreSent(t *testing.T) {
	p := AccessPolicies{Users: []AccessPolicyEntry{}, Groups: []AccessPolicyEntry{}, MachineAccounts: []AccessPolicyEntry{}}
	b, err := p.Marshal()
	if err != nil {
		t.Fatal(err)
	}
	if string(b) != `{"groups":[],"machineAccounts":[],"users":[]}` {
		t.Fatalf("unexpected JSON %s", b)
	}
}
