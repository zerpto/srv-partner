use loco_rs::TestServer;
use serde_json::Value;

use super::{call::call, kinds::Kind};

/// Creates a partner and returns its record.
pub async fn add(request: &TestServer, kind: Kind, token: &str, body: Value) -> Value {
    let (status, resp) = call(request, "POST", kind.path, token, Some(body), None).await;
    assert_eq!(status, 201, "{resp}");
    resp["data"].clone()
}
