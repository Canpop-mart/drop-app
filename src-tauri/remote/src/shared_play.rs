use serde::{Deserialize, Serialize, de::DeserializeOwned};
use url::{Host, Url};

use crate::{
    error::RemoteAccessError,
    requests::{RemoteRequest, generate_url, remote_request},
};

pub struct Coordination {
    url: Url,
    client_id: String,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Invitation {
    pub id: String,
    pub session_id: String,
    pub host_name: String,
    pub game_name: String,
    pub status: String,
    pub seat: Option<u8>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    pub invitations: Vec<Invitation>,
    pub host_game: Option<HostGame>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HostGame {
    pub id: Option<String>,
    pub m_name: String,
}

impl Coordination {
    pub fn new(client_id: String) -> Result<Self, RemoteAccessError> {
        let url = generate_url(&["api", "v1", "client", "shared-play"], &[])?;
        if url.scheme() != "https" && !(url.scheme() == "http" && loopback(&url)) {
            return Err(RemoteAccessError::HandshakeFailed(
                "Shared Play requires HTTPS for a Drop server on another PC.".into(),
            ));
        }
        Ok(Self { url, client_id })
    }

    pub async fn inbox(&self) -> Result<Overview, RemoteAccessError> {
        remote_request(RemoteRequest::get(self.url.clone()).for_client(&self.client_id)?).await
    }

    pub async fn command<T: DeserializeOwned>(
        &self,
        body: &impl Serialize,
    ) -> Result<T, RemoteAccessError> {
        remote_request(RemoteRequest::post(self.url.clone(), body).for_client(&self.client_id)?)
            .await
    }
}

fn loopback(url: &Url) -> bool {
    match url.host() {
        Some(Host::Domain("localhost")) => true,
        Some(Host::Ipv4(ip)) => ip.is_loopback(),
        Some(Host::Ipv6(ip)) => ip.is_loopback(),
        _ => false,
    }
}
