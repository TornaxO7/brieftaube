use crate::{Error, core::*};

#[derive(Debug)]
pub struct Client {
    client: reqwest::Client,

    session: Session,
}

impl Client {
    pub async fn new(server_url: String, cred: Credentials) -> Result<Self, Error> {
        let session_url = format!("{}/.well-known/jmap", server_url);
        let client = reqwest::Client::new();

        let request = client.get(session_url);
        let request = match cred {
            Credentials::BasicAuth { username, password } => {
                request.basic_auth(username, Some(password))
            }
            Credentials::BearerToken(token) => request.bearer_auth(token),
        };

        let session: Session = request.send().await?.error_for_status()?.json().await?;

        Ok(Self { client, session })
    }
}

#[derive(Debug, Clone)]
pub enum Credentials {
    BasicAuth { username: String, password: String },
    BearerToken(String),
}
