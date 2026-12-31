use reqwest::RequestBuilder;
use serde_json::json;

use crate::core::{CapabilityURI, Id, Request, RequestError, Response, Session};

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
    pub async fn new<S: AsRef<str>>(
        server_url: S,
        cred: Credentials,
    ) -> Result<Self, ClientInitError> {
        let session_url = {
            let server = reqwest::Url::parse(server_url.as_ref())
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
        let post = self.auth_request(self.client.post(&self.session.api_url));
        let response = post.json(&request).send().await.unwrap();
        let status = response.status();
        if !status.is_success() {
            return Err(response.json().await.unwrap());
        }

        Ok(response.json().await.unwrap())
    }

    pub fn primary_account(&self, capability: CapabilityURI) -> Option<&Id> {
        self.session.primary_accounts.get(&capability)
    }

    pub fn collation_algorithm(&self) -> &str {
        const ASCII_CASEMAP_COLLATION: &str = "i;ascii-casemap";

        let collation_algorithms = &self.session.capabilities.core.collation_algorithms;

        if collation_algorithms
            .iter()
            .find(|algo| algo.as_str() == ASCII_CASEMAP_COLLATION)
            .is_some()
        {
            ASCII_CASEMAP_COLLATION
        } else {
            collation_algorithms.first().unwrap()
        }
    }

    fn auth_request(&self, request: RequestBuilder) -> RequestBuilder {
        match &self.cred {
            Credentials::BasicAuth { username, password } => {
                request.basic_auth(username, Some(password))
            }
            Credentials::BearerToken(token) => request.bearer_auth(token),
        }
    }
}

/// Binary data thingy
///
/// See https://jmap.io/spec/rfc8620/#section-6
impl Client {
    pub async fn upload_blob(
        &self,
        account_id: Id,
        blob_id: Id,
        ty: String,
        size: u64,
    ) -> Result<Vec<u8>, RequestError> {
        self.inner_blob(&self.session.upload_url, account_id, blob_id, ty, size)
            .await
    }

    pub async fn download_blob(
        &self,
        account_id: Id,
        blob_id: Id,
        ty: String,
        size: u64,
    ) -> Result<Vec<u8>, RequestError> {
        self.inner_blob(&self.session.download_url, account_id, blob_id, ty, size)
            .await
    }

    async fn inner_blob(
        &self,
        url: &str,
        account_id: Id,
        blob_id: Id,
        ty: String,
        size: u64,
    ) -> Result<Vec<u8>, RequestError> {
        let post = self.auth_request(self.client.post(url));

        let response = post
            .json(&json!({
                "accountId": account_id,
                "blob_id": blob_id,
                "type": ty,
                "size": size
            }))
            .send()
            .await
            .unwrap();

        let status = response.status();
        if !status.is_success() {
            return Err(response.json().await.unwrap());
        }

        Ok(response.bytes().await.unwrap().to_vec())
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
