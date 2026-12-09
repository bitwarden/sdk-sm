package sdk

import (
	"encoding/json"
	"errors"
	"fmt"
)

// ErrNotFound is matched by errors.Is when the requested resource doesn't exist or isn't
// accessible to the caller.
var ErrNotFound = errors.New("not found")

// APIError is returned when the SDK reports a failed request.
type APIError struct {
	Message string
	// Code is the SDK's error category. Empty when the error has none.
	Code ErrorCode
}

func (e *APIError) Error() string {
	return "API error: " + e.Message
}

func (e *APIError) Is(target error) bool {
	return target == ErrNotFound && e.Code == NotFound
}

func checkSuccessAndError(responseStr string, v interface{}) error {
	var wrapper struct {
		Success      bool             `json:"success"`
		ErrorMessage *string          `json:"errorMessage"`
		ErrorCode    *ErrorCode       `json:"errorCode"`
		Data         *json.RawMessage `json:"data"`
	}

	err := json.Unmarshal([]byte(responseStr), &wrapper)
	if err != nil {
		return fmt.Errorf("failed to unmarshal wrapper response: %v", err)
	}

	if !wrapper.Success {
		apiErr := &APIError{Message: "unknown"}
		if wrapper.ErrorMessage != nil {
			apiErr.Message = *wrapper.ErrorMessage
		}
		if wrapper.ErrorCode != nil {
			apiErr.Code = *wrapper.ErrorCode
		}
		return apiErr
	}

	err = json.Unmarshal(*wrapper.Data, &v)
	if err != nil {
		return fmt.Errorf("failed to unmarshal response: %v", err)
	}

	return nil
}
