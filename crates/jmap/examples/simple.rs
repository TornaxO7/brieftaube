use jmap::{
    client::Client,
    core::{MethodArguments, datatype::Core, method::Echo},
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

    let echo_content = json!({
        "hello": 45
    })
    .as_object()
    .cloned()
    .unwrap();

    let mut request = jmap::core::Request::new();

    request.push::<Core, Echo>(MethodArguments::new().argument(echo_content.clone()));

    let mut response = client.send(request).await.unwrap();

    let echo_response = response.pop::<Core, Echo>().unwrap().unwrap();

    debug_assert_eq!(echo_response.argument(), &echo_content);
}
