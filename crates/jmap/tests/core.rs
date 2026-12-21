use jmap::core::{Request, requests::Echo};
use serde_json::json;

mod auth;

#[tokio::test]
async fn test() {
    let client = crate::auth::client().await;

    let mut request = Request::new();

    request.push(Echo(json!({
        "six-seveeeeeeeeeeeeeen": 67
    })));

    let _ = client.send(request).await.unwrap();
}
