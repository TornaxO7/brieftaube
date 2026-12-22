use jmap::core::{self, Request};
use serde_json::json;

mod auth;

#[tokio::test]
async fn test() {
    let client = crate::auth::client().await;
    let content = json!({
        "six-seveeeeeeeeeeeeeen": 67
    });

    let mut request = Request::new();

    request.push(core::requests::Echo(content.clone()));

    let mut response = client.send(request).await.unwrap();

    let echo_response: core::responses::Echo = response.pop().unwrap().unwrap();

    assert_eq!(echo_response, core::responses::Echo(content));
}
