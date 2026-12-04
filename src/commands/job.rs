use serde_json::{Value, json};

use crate::client::IaClient;
use crate::error::CliError;

/// Submits a bulk job that applies `operation` to every object in `data`.
///
/// # Errors
///
/// Returns [`CliError::Usage`] if `data` is not a JSON array or the multipart form cannot be
/// built, and otherwise any error from the request (see [`IaClient::request_multipart`]).
pub async fn submit(
    client: &IaClient,
    object_name: &str,
    operation: &str,
    data: Value,
    callback_url: Option<String>,
) -> Result<Value, CliError> {
    if !data.is_array() {
        return Err(CliError::Usage(
            "bulk jobs take a JSON array of objects".into(),
        ));
    }

    let mut request_body_json = json!({
        "objectName": object_name,
        "operation": operation,
        "jobFile": "file",
        "fileContentType": "json",
    });
    if let Some(url) = callback_url {
        request_body_json["callbackURL"] = json!(url);
    }

    // `Value`'s `Display` impl is infallible compact JSON.
    let request_body = request_body_json.to_string();
    let data_bytes = data.to_string().into_bytes();
    let build_form = move || -> Result<reqwest::multipart::Form, CliError> {
        Ok(reqwest::multipart::Form::new()
            .part(
                "ia::requestBody",
                json_part(reqwest::multipart::Part::text(request_body.clone()))?,
            )
            .part(
                "file",
                json_part(
                    reqwest::multipart::Part::bytes(data_bytes.clone()).file_name("job.json"),
                )?,
            ))
    };

    let response = client
        .request_multipart("/services/bulk/job/create", &build_form)
        .await?;
    Ok(response.body.unwrap_or(Value::Null))
}

/// Fetches a bulk job's status, or its result file contents when `download` is set.
///
/// # Errors
///
/// Returns any error from the request (see [`IaClient::request`]).
pub async fn status(client: &IaClient, job_id: &str, download: bool) -> Result<Value, CliError> {
    let response = client
        .request(
            reqwest::Method::GET,
            "/services/bulk/job/status",
            &[
                ("jobId", job_id.to_string()),
                ("download", download.to_string()),
            ],
            &[],
            None,
        )
        .await?;
    Ok(response.body.unwrap_or(Value::Null))
}

fn json_part(part: reqwest::multipart::Part) -> Result<reqwest::multipart::Part, CliError> {
    part.mime_str("application/json").map_err(|mime_error| {
        CliError::Usage(format!("cannot build the bulk job form: {mime_error}"))
    })
}
