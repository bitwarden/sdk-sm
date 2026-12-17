package sdk

import (
	"strings"
	"testing"
)

type fakeRunner struct {
	got      Command
	response string
}

func (f *fakeRunner) RunCommand(command Command) (string, error) {
	f.got = command
	return f.response, nil
}

func TestLoginOidcSuccess(t *testing.T) {
	runner := &fakeRunner{response: `{"success":true,"data":{"authenticated":true}}`}
	if err := NewOidcClient(runner).LoginOidc("key", "/tmp/token"); err != nil {
		t.Fatalf("unexpected error: %v", err)
	}
	if runner.got.LoginOidc == nil || runner.got.LoginOidc.DecryptKey != "key" || runner.got.LoginOidc.OidcTokenFile != "/tmp/token" {
		t.Fatalf("unexpected command: %+v", runner.got)
	}
}

func TestLoginOidcError(t *testing.T) {
	runner := &fakeRunner{response: `{"success":false,"errorMessage":"denied"}`}
	err := NewOidcClient(runner).LoginOidc("key", "/tmp/token")
	if err == nil || !strings.Contains(err.Error(), "denied") {
		t.Fatalf("expected denied error, got %v", err)
	}
}
