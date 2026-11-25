//! `/exchange` answers parse with the `client` feature off: the response types are plain serde
//! and are usable by a caller that does its own HTTP.

use hl_rs::clients::exchange::responses::{ExchangeDataStatus, ExchangeResponseStatusRaw};
use hl_rs::ExchangeResponse;

#[test]
fn an_order_answer_parses_without_the_client() {
    let raw = r#"{"status":"ok","response":{"type":"order","data":{"statuses":[{"resting":{"oid":77}},{"error":"Order must have minimum value of $10."}]}}}"#;
    let parsed: ExchangeResponseStatusRaw = serde_json::from_str(raw).unwrap();
    let response: ExchangeResponse = parsed.into_result().unwrap();
    let statuses = response.order_data().unwrap().statuses;
    assert!(matches!(statuses[0], ExchangeDataStatus::Resting(ref r) if r.oid == 77));
    assert!(matches!(statuses[1], ExchangeDataStatus::Error(_)));
}

#[test]
fn an_err_answer_is_an_api_error_without_the_client() {
    let raw = r#"{"status":"err","response":"User or API Wallet 0x00 does not exist."}"#;
    let parsed: ExchangeResponseStatusRaw = serde_json::from_str(raw).unwrap();
    assert!(parsed.into_result().is_err());
}
