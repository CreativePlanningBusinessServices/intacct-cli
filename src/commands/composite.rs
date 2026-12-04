use serde_json::Value;

use crate::client::IaClient;
use crate::error::CliError;

/// Runs 2-10 sub-requests in one composite call.
///
/// # Errors
///
/// Returns [`CliError::Usage`] if `sub_requests` is not a JSON array of 2-10 items, and otherwise
/// any error from the request (see [`IaClient::request`]).
pub async fn run(client: &IaClient, sub_requests: Value) -> Result<Value, CliError> {
    let sub_request_count = sub_requests.as_array().map(Vec::len);
    if !sub_request_count.is_some_and(|count| (2..=10).contains(&count)) {
        return Err(CliError::Usage(
            "composite takes a JSON array of 2-10 sub-requests".into(),
        ));
    }

    let response = client
        .request(
            reqwest::Method::POST,
            "/services/core/composite",
            &[],
            &[],
            Some(&sub_requests),
        )
        .await?;

    Ok(response.body.unwrap_or(Value::Null))
}

/// Returns the session id behind the current access token.
///
/// # Errors
///
/// Returns any error from the request (see [`IaClient::request`]).
pub async fn session_id(client: &IaClient) -> Result<Value, CliError> {
    let response = client
        .request(
            reqwest::Method::GET,
            "/services/core/session/id",
            &[],
            &[],
            None,
        )
        .await?;

    Ok(response.body.unwrap_or(Value::Null))
}
