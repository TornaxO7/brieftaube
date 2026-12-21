use jmap::{client::Client, core::requests::Echo};
use serde_json::json;

#[tokio::main]
async fn main() {
    let client = Client::new(
        "http://localhost:50000".into(),
        ("admin@example.org", "4EQSU9CDT0mccfgK").into(),
    )
    .await
    .unwrap();

    let mut request = jmap::core::Request::new();

    request.push(Echo(json!({
        "hello": 45
    })));

    dbg!(client.send(request).await.unwrap());
}
