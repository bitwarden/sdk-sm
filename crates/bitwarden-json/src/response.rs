use std::error::Error;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[schemars(rename = "Response_for_{T}")]
pub struct Response<T: Serialize + JsonSchema> {
    /// Whether or not the SDK request succeeded.
    pub success: bool,
    /// A message for any error that may occur. Populated if `success` is false.
    pub error_message: Option<String>,
    /// Machine-readable category of the error, so bindings can branch without parsing
    /// `error_message`. Only set for errors that have a category.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_code: Option<ErrorCode>,
    /// The response data. Populated if `success` is true.
    pub data: Option<T>,
}

impl<T: Serialize + JsonSchema> Response<T> {
    pub fn new<TErr: Error>(response: Result<T, TErr>) -> Self {
        match response {
            Ok(data) => Self {
                success: true,
                error_message: None,
                error_code: None,
                data: Some(data),
            },
            Err(err) => Self {
                success: false,
                error_message: Some(err.to_string()),
                error_code: None,
                data: None,
            },
        }
    }
}

#[derive(Serialize, Deserialize, Debug, JsonSchema, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ErrorCode {
    /// The resource doesn't exist or isn't accessible to the caller.
    NotFound,
}

impl Response<()> {
    pub fn error(message: String) -> Self {
        Self {
            success: false,
            error_message: Some(message),
            error_code: None,
            data: None,
        }
    }
}

pub(crate) trait ResponseIntoString {
    fn into_string(self) -> String;
}

impl<T: Serialize + JsonSchema, E: Error> ResponseIntoString for Result<T, E> {
    fn into_string(self) -> String {
        Response::new(self).into_string()
    }
}

pub(crate) trait ResponseIntoStringNotFound<E> {
    /// Like [`ResponseIntoString::into_string`], but tags the error with [`ErrorCode::NotFound`]
    /// when `is_not_found` says so. Takes a closure because the Secrets Manager error type isn't
    /// nameable outside its crate.
    fn into_string_not_found(self, is_not_found: impl FnOnce(&E) -> bool) -> String;
}

impl<T: Serialize + JsonSchema, E: Error> ResponseIntoStringNotFound<E> for Result<T, E> {
    fn into_string_not_found(self, is_not_found: impl FnOnce(&E) -> bool) -> String {
        let code = self
            .as_ref()
            .err()
            .and_then(|e| is_not_found(e).then_some(ErrorCode::NotFound));
        let mut response = Response::new(self);
        response.error_code = code;
        response.into_string()
    }
}

impl<T: Serialize + JsonSchema> ResponseIntoString for Response<T> {
    fn into_string(self) -> String {
        match serde_json::to_string(&self) {
            Ok(ser) => ser,
            Err(e) => {
                let error = Response::error(format!("Failed to serialize Response: {}", e));
                serde_json::to_string(&error).expect("Serialize should be infallible")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug)]
    struct TestError;

    impl std::fmt::Display for TestError {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("missing")
        }
    }

    impl Error for TestError {}

    #[test]
    fn not_found_sets_error_code() {
        let json = Err::<(), _>(TestError).into_string_not_found(|_| true);
        assert_eq!(
            json,
            r#"{"success":false,"errorMessage":"missing","errorCode":"notFound","data":null}"#
        );
    }

    #[test]
    fn other_errors_omit_error_code() {
        let json = Err::<(), _>(TestError).into_string_not_found(|_| false);
        assert_eq!(
            json,
            r#"{"success":false,"errorMessage":"missing","data":null}"#
        );
    }
}
