use log::{debug, info};
use serde::{Deserialize, Serialize};

use crate::{
    error::RemoteAccessError,
    requests::{RemoteRequest, generate_url, remote_request, remote_request_ok},
};

// ── Request bodies ──────────────────────────────────────────────────

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct StartSessionBody {
    #[serde(skip_serializing_if = "Option::is_none")]
    game_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    sunshine_port: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    host_local_ip: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    host_external_ip: Option<String>,
}

impl StartSessionBody {
    fn for_host(game_id: Option<&str>, host_local_ip: Option<&str>, sunshine_port: u16) -> Self {
        Self {
            game_id: game_id.map(str::to_string),
            sunshine_port: Some(sunshine_port),
            host_local_ip: host_local_ip.map(str::to_string),
            host_external_ip: None,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ReadyBody {
    session_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pairing_pin: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SessionIdBody {
    session_id: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct StopBody {
    session_id: String,
    /// Why the host gave up, in words for whoever pressed Play. Left out
    /// entirely for a stop the user asked for — the server only overwrites a
    /// stored reason when a new one arrives.
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct HeartbeatBody {
    session_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    status: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RequestStreamBody {
    game_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    target_client_id: Option<String>,
    /// JSON-serialized UserConfiguration from the requesting client.
    /// The host applies this as an override so the Deck's widescreen/quality
    /// settings take effect during streaming.
    #[serde(skip_serializing_if = "Option::is_none")]
    game_config: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AcceptRequestBody {
    session_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    sunshine_port: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    host_local_ip: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pairing_pin: Option<String>,
}

impl AcceptRequestBody {
    fn for_host(
        session_id: &str,
        pairing_pin: Option<&str>,
        host_local_ip: Option<&str>,
        sunshine_port: u16,
    ) -> Self {
        Self {
            session_id: session_id.to_string(),
            sunshine_port: Some(sunshine_port),
            host_local_ip: host_local_ip.map(str::to_string),
            pairing_pin: pairing_pin.map(str::to_string),
        }
    }
}

// ── Response types ──────────────────────────────────────────────────

#[derive(Deserialize, Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct StartSessionResponse {
    pub session_id: String,
}

#[derive(Deserialize, Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct StreamingSessionHost {
    pub id: String,
    pub name: String,
    pub platform: String,
}

#[derive(Deserialize, Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct StreamingSessionGame {
    pub id: String,
    #[serde(rename = "mName")]
    pub m_name: String,
}

#[derive(Deserialize, Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct StreamingSession {
    pub id: String,
    pub status: String,
    pub host_client: StreamingSessionHost,
    pub game: Option<StreamingSessionGame>,
    pub sunshine_port: u16,
    pub host_local_ip: Option<String>,
    pub host_external_ip: Option<String>,
    pub has_pairing_pin: bool,
    /// Why the host gave up, when it did. Present on a `Stopped` session that
    /// failed; `None` for a healthy session or a stop the user asked for.
    /// `default` so a server that predates the field still deserializes.
    #[serde(default)]
    pub error: Option<String>,
    pub created_at: String,
    pub last_heartbeat: String,
}

#[derive(Deserialize, Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct StreamingConnectionInfo {
    pub id: String,
    pub status: String,
    pub host_client: StreamingSessionHost,
    pub game: Option<StreamingSessionGame>,
    pub sunshine_port: u16,
    pub host_local_ip: Option<String>,
    pub host_external_ip: Option<String>,
    pub pairing_pin: Option<String>,
    /// Set only on a session the host failed out of; see `StreamingSession`.
    #[serde(default)]
    pub error: Option<String>,
}

// ── API functions ───────────────────────────────────────────────────

/// Register a new streaming session on the server.
pub async fn start_streaming_session(
    game_id: Option<&str>,
    host_local_ip: Option<&str>,
    sunshine_port: u16,
) -> Result<String, RemoteAccessError> {
    let url = generate_url(&["/api/v1/client/streaming/start"], &[])?;
    let body = StartSessionBody::for_host(game_id, host_local_ip, sunshine_port);

    let data: StartSessionResponse = remote_request(RemoteRequest::post(url, &body)).await?;
    info!("Started streaming session {}", data.session_id);
    Ok(data.session_id)
}

/// Mark a streaming session as ready (Sunshine is up and accepting connections).
pub async fn mark_session_ready(
    session_id: &str,
    pairing_pin: Option<&str>,
) -> Result<(), RemoteAccessError> {
    let url = generate_url(&["/api/v1/client/streaming/ready"], &[])?;
    let body = ReadyBody {
        session_id: session_id.to_string(),
        pairing_pin: pairing_pin.map(|s| s.to_string()),
    };

    remote_request_ok(RemoteRequest::post(url, &body)).await?;
    info!("Marked streaming session {} as ready", session_id);
    Ok(())
}

/// Stop a streaming session.
pub async fn stop_streaming_session(session_id: &str) -> Result<(), RemoteAccessError> {
    stop_streaming_session_with_error(session_id, None).await
}

/// Stop a streaming session and record why.
///
/// The reason travels with the session so the device that asked for the stream
/// can say what went wrong. A host that fails silently leaves that device
/// waiting out a timeout and then blaming the network.
pub async fn stop_streaming_session_with_error(
    session_id: &str,
    error: Option<&str>,
) -> Result<(), RemoteAccessError> {
    let url = generate_url(&["/api/v1/client/streaming/stop"], &[])?;
    let body = StopBody {
        session_id: session_id.to_string(),
        // The server caps this at 500 characters; a longer reason would fail
        // validation and take the stop down with it.
        error: error.map(|e| e.chars().take(500).collect()),
    };

    remote_request_ok(RemoteRequest::post(url, &body)).await?;
    info!("Stopped streaming session {}", session_id);
    Ok(())
}

/// Send a heartbeat for an active streaming session.
pub async fn heartbeat_streaming(
    session_id: &str,
    status: Option<&str>,
) -> Result<(), RemoteAccessError> {
    let url = generate_url(&["/api/v1/client/streaming/heartbeat"], &[])?;
    let body = HeartbeatBody {
        session_id: session_id.to_string(),
        status: status.map(|s| s.to_string()),
    };

    remote_request_ok(RemoteRequest::post(url, &body)).await?;
    // Once every few seconds for the whole length of a stream. The start and
    // stop lines either side of it are what a reader is actually looking for.
    debug!("Heartbeat sent for streaming session {}", session_id);
    Ok(())
}

/// List all active streaming sessions for this user.
pub async fn list_streaming_sessions() -> Result<Vec<StreamingSession>, RemoteAccessError> {
    let url = generate_url(&["/api/v1/client/streaming/sessions"], &[])?;
    let sessions: Vec<StreamingSession> = remote_request(RemoteRequest::get(url)).await?;
    // Polled every 15s by any open game page, so this is one of the noisiest
    // lines in the log and says nothing a reader needs at INFO.
    debug!("Fetched {} streaming sessions", sessions.len());
    Ok(sessions)
}

/// Get connection info for joining a streaming session.
pub async fn get_streaming_connection_info(
    session_id: &str,
) -> Result<StreamingConnectionInfo, RemoteAccessError> {
    let url = generate_url(&["/api/v1/client/streaming/connect"], &[])?;
    let body = SessionIdBody {
        session_id: session_id.to_string(),
    };

    let info: StreamingConnectionInfo = remote_request(RemoteRequest::post(url, &body)).await?;
    info!("Got connection info for session {}", session_id);
    Ok(info)
}

// ── Push-based streaming (client requests, host fulfills) ──────────

#[derive(Deserialize, Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct PendingStreamRequest {
    pub session_id: String,
    pub game_id: Option<String>,
    pub game: Option<StreamingSessionGame>,
    pub requesting_client: Option<StreamingSessionHost>,
    pub created_at: String,
    /// JSON-serialized UserConfiguration from the requesting client.
    #[serde(default)]
    pub game_config: Option<String>,
}

/// Request a stream from another client (called by the receiving device).
/// If `target_client_id` is provided, only that specific device will see the request.
/// `game_config` is the JSON-serialized UserConfiguration from this client,
/// which the host will apply as an override during streaming.
pub async fn request_stream(
    game_id: &str,
    target_client_id: Option<&str>,
    game_config: Option<String>,
) -> Result<String, RemoteAccessError> {
    let url = generate_url(&["/api/v1/client/streaming/request"], &[])?;
    let body = RequestStreamBody {
        game_id: game_id.to_string(),
        target_client_id: target_client_id.map(|s| s.to_string()),
        game_config,
    };

    let data: StartSessionResponse = remote_request(RemoteRequest::post(url, &body)).await?;
    info!("Requested stream, session {}", data.session_id);
    Ok(data.session_id)
}

/// Poll for pending stream requests from other clients.
pub async fn poll_pending_requests() -> Result<Vec<PendingStreamRequest>, RemoteAccessError> {
    let url = generate_url(&["/api/v1/client/streaming/pending-requests"], &[])?;
    let requests: Vec<PendingStreamRequest> = remote_request(RemoteRequest::get(url)).await?;
    Ok(requests)
}

/// Accept a pending stream request (called by the host).
pub async fn accept_stream_request(
    session_id: &str,
    pairing_pin: Option<&str>,
    host_local_ip: Option<&str>,
    sunshine_port: u16,
) -> Result<(), RemoteAccessError> {
    let url = generate_url(&["/api/v1/client/streaming/accept"], &[])?;
    let body = AcceptRequestBody::for_host(session_id, pairing_pin, host_local_ip, sunshine_port);

    remote_request_ok(RemoteRequest::post(url, &body)).await?;
    info!("Accepted stream request {}", session_id);
    Ok(())
}

// ── Device listing ───────────────────────────────────────────────────

#[derive(Deserialize, Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ClientDevice {
    pub id: String,
    pub name: String,
    pub platform: String,
    pub last_connected: String,
    pub is_self: bool,
    #[serde(default)]
    pub has_game: Option<bool>,
}

/// List all registered client devices for the current user.
/// If `game_id` is provided, each device includes `has_game` indicating install status.
pub async fn list_devices(game_id: Option<&str>) -> Result<Vec<ClientDevice>, RemoteAccessError> {
    let query: Vec<(&str, &str)> = match game_id {
        Some(gid) => vec![("gameId", gid)],
        None => vec![],
    };
    let url = generate_url(&["/api/v1/client/devices"], &query)?;
    let devices: Vec<ClientDevice> = remote_request(RemoteRequest::get(url)).await?;
    debug!("Fetched {} devices", devices.len());
    Ok(devices)
}

// ── Remote install ───────────────────────────────────────────────────

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RemoteInstallBody {
    game_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    target_client_id: Option<String>,
}

/// Request a remote install of a game on another device.
pub async fn request_remote_install(
    game_id: &str,
    target_client_id: Option<&str>,
) -> Result<(), RemoteAccessError> {
    let url = generate_url(&["/api/v1/client/streaming/remote-install"], &[])?;
    let body = RemoteInstallBody {
        game_id: game_id.to_string(),
        target_client_id: target_client_id.map(|s| s.to_string()),
    };

    remote_request_ok(RemoteRequest::post(url, &body)).await?;
    info!("Requested remote install for game {}", game_id);
    Ok(())
}

// ── Installed games sync ─────────────────────────────────────────────

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SyncInstalledBody {
    game_ids: Vec<String>,
}

/// Report this client's installed game IDs to the server.
pub async fn sync_installed_games(game_ids: Vec<String>) -> Result<(), RemoteAccessError> {
    let url = generate_url(&["/api/v1/client/sync-installed"], &[])?;
    let body = SyncInstalledBody { game_ids };

    remote_request_ok(RemoteRequest::post(url, &body)).await?;
    info!("Synced installed games to server");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_requests_advertise_the_hosts_actual_port() {
        for port in [47989, 48989] {
            let start = StartSessionBody::for_host(None, Some("192.0.2.1"), port);
            let accept = AcceptRequestBody::for_host("session", None, None, port);
            assert_eq!(serde_json::to_value(start).unwrap()["sunshinePort"], port);
            assert_eq!(serde_json::to_value(accept).unwrap()["sunshinePort"], port);
        }
    }
}
