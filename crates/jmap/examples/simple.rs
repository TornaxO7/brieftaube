use jmap::client::Client;

#[tokio::main]
async fn main() {
    let _client = Client::new(
        "http://localhost:50000".into(),
        ("admin@example.org", "4EQSU9CDT0mccfgK").into(),
    )
    .await
    .unwrap();
}
