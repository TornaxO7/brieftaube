use jmap::core::{EchoRequest, EchoResponse, Request};
use serde_json::json;

mod auth;

#[tokio::test]
async fn test() {
    let client = crate::auth::client().await;
    let content = json!({
        "six-seveeeeeeeeeeeeeen": 67
    });

    let mut request = Request::new();

    request.push(EchoRequest::builder().argument(content.clone()).build());

    let mut response = client.send(request).await.unwrap();

    let echo_response: EchoResponse = response.pop().unwrap().unwrap();

    assert_eq!(echo_response, EchoResponse(content));
}
