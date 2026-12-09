package sdk

import (
	"errors"
	"testing"
)

func TestNotFoundResponseMatchesErrNotFound(t *testing.T) {
	err := checkSuccessAndError(`{"success":false,"errorMessage":"404 Not Found","errorCode":"notFound"}`, nil)
	if !errors.Is(err, ErrNotFound) {
		t.Fatalf("expected ErrNotFound, got %v", err)
	}
	if err.Error() != "API error: 404 Not Found" {
		t.Fatalf("unexpected message %q", err.Error())
	}
}

func TestOtherErrorsDontMatchErrNotFound(t *testing.T) {
	err := checkSuccessAndError(`{"success":false,"errorMessage":"boom"}`, nil)
	if err == nil || errors.Is(err, ErrNotFound) {
		t.Fatalf("expected a non-NotFound error, got %v", err)
	}
	var apiErr *APIError
	if !errors.As(err, &apiErr) || apiErr.Message != "boom" {
		t.Fatalf("expected an APIError, got %v", err)
	}
}
