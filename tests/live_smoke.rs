//! Real-API smoke tests. Excluded from CI (all #[ignore]).
//! Run: INTACCT_LIVE_ALIAS=<alias> cargo test --test live_smoke -- --ignored --nocapture
use intacct_cli::commands::{describe, object, query};
use intacct_cli::context::context_for;

const LIVE_ALIAS_HINT: &str = "set INTACCT_LIVE_ALIAS to a configured account alias";

fn live_alias() -> Result<String, std::env::VarError> {
    std::env::var("INTACCT_LIVE_ALIAS")
}

#[tokio::test]
#[ignore = "hits a real Intacct company; run with INTACCT_LIVE_ALIAS=<alias> cargo test --test live_smoke -- --ignored"]
async fn model_service_lists_objects() {
    let alias = live_alias().expect(LIVE_ALIAS_HINT);
    let context = context_for(Some(&alias), None).unwrap();
    let result =
        describe::list_resources(&context.client, "object", Some("^accounts-payable/".into()))
            .await
            .unwrap();
    println!("{result}");
    let listed = result["ia::result"].as_array().unwrap();
    assert!(!listed.is_empty(), "expected accounts-payable objects");
    assert!(listed.iter().all(|resource| {
        resource["apiObject"]
            .as_str()
            .unwrap()
            .starts_with("objects/accounts-payable/")
    }));
}

#[tokio::test]
#[ignore = "hits a real Intacct company; run with INTACCT_LIVE_ALIAS=<alias> cargo test --test live_smoke -- --ignored"]
async fn query_reads_vendors() {
    let alias = live_alias().expect(LIVE_ALIAS_HINT);
    let context = context_for(Some(&alias), None).unwrap();
    let body = serde_json::json!({
        "object": "accounts-payable/vendor",
        "fields": ["key", "id", "name"],
        "size": 5
    });
    let result = query::run(&context.client, body, false).await.unwrap();
    println!("{result}");
}

#[tokio::test]
#[ignore = "hits a real Intacct company; run with INTACCT_LIVE_ALIAS=<alias> cargo test --test live_smoke -- --ignored"]
async fn object_list_pages() {
    let alias = live_alias().expect(LIVE_ALIAS_HINT);
    let context = context_for(Some(&alias), None).unwrap();
    let result = object::list(
        &context.client,
        "general-ledger/account",
        None,
        Some(5),
        false,
    )
    .await
    .unwrap();
    println!("{result}");
}
