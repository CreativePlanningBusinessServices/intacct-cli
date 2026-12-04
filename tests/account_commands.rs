mod common;

use intacct_cli::commands::account;
use serde_json::json;
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn test_command_hits_the_model_service() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/services/core/model"))
        .and(query_param("name", "company-config/user"))
        .and(query_param("schema", "false"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"ia::result": {"name": "user"}})),
        )
        .expect(1)
        .mount(&server)
        .await;

    let context = intacct_cli::context::AccountContext {
        alias: "prod".into(),
        company_id: "creativeplanning".into(),
        client: common::client_for(&server),
    };
    let result = account::test(&context).await.unwrap();
    assert_eq!(result["ok"], true);
}
