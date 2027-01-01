use jmap::{client::Client, core::EchoRequest};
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

    request.push(
        EchoRequest::builder()
            .argument(json!({
                "hello": 45
            }))
            .build(),
    );

    dbg!(client.send(request).await.unwrap());
}
