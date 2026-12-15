package sdk

import (
	"os"
	"strings"
	"testing"
)

func TestClientSettingsSendTheSdkGoVersion(t *testing.T) {
	want, err := os.ReadFile(".version")
	if err != nil {
		t.Fatal(err)
	}
	settings := newClientSettings(nil, nil)
	if settings.BitwardenClientVersion == nil || *settings.BitwardenClientVersion != strings.TrimSpace(string(want)) {
		t.Fatalf("expected client version %q, got %v", want, settings.BitwardenClientVersion)
	}
	if settings.DeviceType == nil || *settings.DeviceType != DeviceType("SDK") {
		t.Fatalf("expected the SDK device type, got %v", settings.DeviceType)
	}
}
