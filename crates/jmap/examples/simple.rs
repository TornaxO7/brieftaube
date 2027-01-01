use jmap::{
    client::Client,
    core::{EchoRequest, EchoResponse},
};
use serde_json::json;

#[tokio::main]
async fn main() {
    let client = Client::new(
        "http://localhost:50000",
        ("admin@example.org", "epic-password").into(),
    )
    .await
    .unwrap();

    let mut request = jmap::core::Request::new();

    let echo_content = json!({
        "hello": 45
    });

    request.push(
        EchoRequest::builder()
            .argument(echo_content.clone())
            .build(),
    );

    let mut response = client.send(request).await.unwrap();

    let echo_response = response.pop::<EchoResponse>().unwrap().unwrap();

    debug_assert_eq!(echo_response.0, echo_content);
}
