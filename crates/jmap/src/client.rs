use crate::core::*;

#[derive(thiserror::Error, Debug)]
pub enum ClientInitError {
    #[error("Couldn't parse `server_url`: {0}")]
    ParseServerUrl(url::ParseError),

    #[error("Couldn't send session request: {0}")]
    SendRequest(reqwest::Error),

    #[error(transparent)]
    RequestError(RequestError),

    #[error("Couldn't parse jmap session response as json:\n{0}")]
    ParseJmapSessionResponse(reqwest::Error),
}

#[derive(Debug)]
pub struct Client {
    client: reqwest::Client,
    session: Session,
    cred: Credentials,
}

impl Client {
    pub async fn new(server_url: String, cred: Credentials) -> Result<Self, ClientInitError> {
        let session_url = {
            let server = reqwest::Url::parse(server_url.as_str())
                .map_err(ClientInitError::ParseServerUrl)?;
            server
                .join("/.well-known/jmap")
                .map_err(ClientInitError::ParseServerUrl)?
        };
        let client = reqwest::Client::new();

        let request = client.get(session_url);
        let request = match &cred {
            Credentials::BasicAuth { username, password } => {
                request.basic_auth(username, Some(password))
            }
            Credentials::BearerToken(token) => request.bearer_auth(token),
        };

        let response = request.send().await.map_err(ClientInitError::SendRequest)?;
        let status = response.status();
        if !status.is_success() {
            let body = response
                .text()
                .await
                .unwrap_or("Couldn't retrieve error body. Connection maybe got aborted?".into());

            let request_error: RequestError = serde_json::from_str(&body).unwrap();
            return Err(ClientInitError::RequestError(request_error));
        }

        let session: Session = response
            .json()
            .await
            .map_err(ClientInitError::ParseJmapSessionResponse)?;

        Ok(Self {
            client,
            session,
            cred,
        })
    }

    pub async fn send(&self, request: Request) -> Result<Response, RequestError> {
        let post = self.client.post(&self.session.api_url);
        let post = match &self.cred {
            Credentials::BasicAuth { username, password } => {
                post.basic_auth(username, Some(password))
            }
            Credentials::BearerToken(token) => post.bearer_auth(token),
        };

        let response = post.json(&request).send().await.unwrap();
        let status = response.status();
        if !status.is_success() {
            return Err(response.json().await.unwrap());
        }

        Ok(response.json().await.unwrap())
    }
}

#[derive(Debug, Clone)]
pub enum Credentials {
    BasicAuth { username: String, password: String },
    BearerToken(String),
}

impl From<(&str, &str)> for Credentials {
    fn from(cred: (&str, &str)) -> Self {
        Self::BasicAuth {
            username: cred.0.into(),
            password: cred.1.into(),
        }
    }
}
