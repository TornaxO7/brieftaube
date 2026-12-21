use jmap::client::Client;

pub const SERVER_URL: &str = "http://localhost:50000";
pub const ADMIN_NAME: &str = "admin@example.org";
pub const ADMIN_PASSWORD: &str = "4EQSU9CDT0mccfgK";

pub async fn client() -> Client {
    Client::new(SERVER_URL, (ADMIN_NAME, ADMIN_PASSWORD).into())
        .await
        .unwrap()
}
