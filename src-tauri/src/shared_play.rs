mod transport;

use std::{
    net::{Ipv4Addr, SocketAddrV4},
    path::{Path, PathBuf},
    sync::{Arc, LazyLock},
    time::Duration,
};

use chrono::{DateTime, Utc};
use remote::shared_play::{Coordination, HostGame, Invitation};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    process::Command,
    sync::{Mutex, watch},
    task::{JoinHandle, JoinSet},
    time::{interval, timeout},
};
use transport::Identity;

const LOCAL: Ipv4Addr = Ipv4Addr::LOCALHOST;
const PULSE: Duration = Duration::from_secs(3);
const DEADLINE: Duration = Duration::from_secs(8);
const HOST_HASH: &str = "101f227991d09406bd073df4cbd8ecf9b50be7dee5860c6d487335af98d69d9b";
const RECEIVER_HASH: &str = "3d37ed78c4d3eaeeffc1f398af19edde23d0ce58fa1a46082628c2168f730a87";
const ADMITTED: u8 = 1;
static CURRENT: LazyLock<Mutex<Option<Session>>> = LazyLock::new(|| Mutex::new(None));

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Guest {
    id: String,
    name: String,
    status: String,
    seat: Option<u8>,
    #[serde(skip_serializing)]
    certificate: Option<String>,
    #[serde(skip_serializing)]
    lease_expires_at: Option<DateTime<Utc>>,
    #[serde(skip_serializing)]
    admission_expires_at: Option<DateTime<Utc>>,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct HostPulse {
    lease_expires_at: DateTime<Utc>,
    guests: Vec<Guest>,
}

#[derive(Deserialize)]
struct Endpoint {
    address: Ipv4Addr,
    port: u16,
    certificate: String,
    seat: u8,
}

struct Session {
    id: String,
    host: bool,
    api: Arc<Coordination>,
    guests: Option<watch::Sender<HostPulse>>,
    host_control: Arc<Mutex<()>>,
    task: JoinHandle<Result<(), String>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Panel {
    available: bool,
    can_host: bool,
    can_join: bool,
    host_game: Option<HostGame>,
    invitations: Vec<Invitation>,
    hosting: bool,
    receiving: bool,
    guests: Vec<Guest>,
    error: Option<String>,
}

fn io_error(error: impl std::fmt::Display) -> String {
    error.to_string()
}

fn stage() -> PathBuf {
    let profile = database::db::DATA_ROOT_DIR.join("shared-play/stage");
    if profile.is_dir() {
        profile
    } else {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("target/shared-play-streets-game")
    }
}

#[tauri::command]
pub fn shared_play_preview_available() -> bool {
    cfg!(all(windows, debug_assertions))
}

fn coordination() -> Result<Arc<Coordination>, String> {
    let client_id = database::borrow_db_checked()
        .auth
        .as_ref()
        .map(|auth| auth.client_id.clone())
        .ok_or("Sign in to use Shared Play.")?;
    Coordination::new(client_id).map(Arc::new).map_err(io_error)
}

async fn rpc<T: serde::de::DeserializeOwned>(api: &Coordination, body: Value) -> Result<T, String> {
    timeout(DEADLINE, api.command(&body))
        .await
        .map_err(|_| "Shared Play could not reach the Drop server in time.".to_string())?
        .map_err(io_error)
}

#[tauri::command]
pub async fn shared_play_panel() -> Result<Panel, String> {
    let mut panel = Panel {
        available: false,
        can_host: false,
        can_join: false,
        host_game: None,
        invitations: Vec::new(),
        hosting: false,
        receiving: false,
        guests: Vec::new(),
        error: None,
    };
    if !shared_play_preview_available() {
        return Ok(panel);
    }
    let mut current = CURRENT.lock().await;
    if current
        .as_ref()
        .is_some_and(|session| session.task.is_finished())
        && let Some(session) = current.take()
    {
        panel.error = session.task.await.map_err(io_error)?.err();
    }
    if let Some(session) = current.as_ref() {
        panel.hosting = session.host;
        panel.receiving = !session.host;
        if let Some(guests) = &session.guests {
            panel.guests = guests.borrow().guests.clone();
        }
    }
    drop(current);
    let api = coordination()?;
    match api.inbox().await {
        Ok(overview) => {
            panel.invitations = overview.invitations;
            panel.host_game = overview.host_game;
        }
        Err(remote::error::RemoteAccessError::ServerError { status: 404, .. }) => return Ok(panel),
        Err(error) => return Err(io_error(error)),
    }
    panel.available = true;
    panel.can_host = stage().join("bin/monopolystreets.exe").is_file()
        && stage().join("game/default.xex").is_file();
    panel.can_join = stage().join("bin/streets_net.exe").is_file();
    Ok(panel)
}

fn private_address(ip: Ipv4Addr) -> bool {
    let [a, b, _, _] = ip.octets();
    ip == LOCAL || ip.is_private() || (a == 100 && (64..=127).contains(&b))
}

#[tauri::command]
pub async fn shared_play_host(game_id: Option<String>, address: String) -> Result<(), String> {
    if !shared_play_preview_available() {
        return Err("Shared Play is unavailable on this build.".into());
    }
    let mut current = CURRENT.lock().await;
    if current.is_some() {
        return Err("Close the current Shared Play session first.".into());
    }
    let address: Ipv4Addr = address.parse().map_err(|_| "Enter a local IPv4 address.")?;
    if !private_address(address) {
        return Err("Enter a local IPv4 address.".into());
    }
    let root = stage();
    let exe = root.join("bin/monopolystreets.exe");
    let bytes = tokio::fs::read(&exe)
        .await
        .map_err(|_| "The Shared Play test build of Monopoly Streets is missing.")?;
    if hex::encode(Sha256::digest(bytes)) != HOST_HASH || !root.join("game/default.xex").is_file() {
        return Err(
            "The staged Monopoly Streets build does not match the verified test build.".into(),
        );
    }
    let session_id = uuid::Uuid::new_v4().to_string();
    let run = database::db::DATA_ROOT_DIR
        .join("shared-play")
        .join(&session_id);
    tokio::fs::create_dir_all(&run).await.map_err(io_error)?;
    let listener = TcpListener::bind(SocketAddrV4::new(address, 0))
        .await
        .map_err(io_error)?;
    let port = listener.local_addr().map_err(io_error)?.port();
    let reservation = TcpListener::bind(SocketAddrV4::new(LOCAL, 0))
        .await
        .map_err(io_error)?;
    let game_address = reservation.local_addr().map_err(io_error)?;
    let identity = Identity::new(true)?;
    let api = coordination()?;
    let initial: HostPulse = {
        let lease: Lease = rpc(
            &api,
            json!({
                "action": "host", "sessionId": session_id, "gameId": game_id,
                "address": address, "port": port, "certificate": identity.public_certificate(),
            }),
        )
        .await?;
        HostPulse {
            lease_expires_at: lease.lease_expires_at,
            guests: Vec::new(),
        }
    };
    drop(reservation);
    let game_log = run.join("game.log");
    let game = Command::new(exe)
        .current_dir(&run)
        .args(["--net_host", "--fullscreen=false", "--mnk_mode=true"])
        .arg(format!("--net_port={}", game_address.port()))
        .arg(format!("--game_data_root={}", root.join("game").display()))
        .arg(format!(
            "--user_data_root={}",
            run.join("profile").display()
        ))
        .arg(format!("--cache_root={}", run.join("cache").display()))
        .arg(format!("--log_file={}", game_log.display()))
        .spawn();
    let game = match game {
        Ok(game) => game,
        Err(error) => {
            let _ = rpc::<Value>(&api, json!({"action":"end","sessionId":session_id})).await;
            return Err(io_error(error));
        }
    };
    let (guests, _) = watch::channel(initial);
    let host_control = Arc::new(Mutex::new(()));
    let task = tokio::spawn(run_host(Host {
        session_id: session_id.clone(),
        api: api.clone(),
        listener,
        game_address,
        game_log,
        identity,
        guests: guests.clone(),
        game,
        control: host_control.clone(),
    }));
    *current = Some(Session {
        id: session_id,
        host: true,
        api,
        guests: Some(guests),
        host_control,
        task,
    });
    Ok(())
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Lease {
    lease_expires_at: DateTime<Utc>,
}

struct Host {
    session_id: String,
    api: Arc<Coordination>,
    listener: TcpListener,
    game_address: std::net::SocketAddr,
    game_log: PathBuf,
    identity: Identity,
    guests: watch::Sender<HostPulse>,
    game: tokio::process::Child,
    control: Arc<Mutex<()>>,
}

async fn run_host(mut host: Host) -> Result<(), String> {
    let result = host.serve().await;
    let _ = rpc::<Value>(
        &host.api,
        json!({"action":"end","sessionId":host.session_id}),
    )
    .await;
    result
}

impl Host {
    async fn serve(&mut self) -> Result<(), String> {
        timeout(DEADLINE, async {
            let ready = format!("hosting on port {}", self.game_address.port());
            loop {
                if tokio::fs::read_to_string(&self.game_log)
                    .await
                    .is_ok_and(|log| log.contains(&ready))
                {
                    return;
                }
                tokio::time::sleep(Duration::from_millis(200)).await;
            }
        })
        .await
        .map_err(|_| "Monopoly Streets could not start its local stream.")?;
        let mut refresh = interval(PULSE);
        refresh.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        let mut peers = JoinSet::new();
        loop {
            tokio::select! {
                exited = self.game.wait() => return exited.map(|_| ()).map_err(io_error),
                _ = refresh.tick() => {
                    let _control = self.control.lock().await;
                    let next: HostPulse = rpc(&self.api, json!({"action":"hostPulse","sessionId":self.session_id})).await?;
                    self.guests.send_replace(next);
                }
                _ = peers.join_next(), if !peers.is_empty() => {},
                accepted = self.listener.accept(), if peers.len() < 8 => {
                    let (socket, _) = accepted.map_err(io_error)?;
                    let roster = self.guests.borrow();
                    let mut certificates = roster.guests.iter().filter(|g| {
                        g.status == "Accepted" && g.admission_expires_at.is_some_and(|at| at > Utc::now())
                    }).filter_map(|g| g.certificate.as_deref()).peekable();
                    if certificates.peek().is_none() {
                        continue;
                    }
                    let acceptor = self.identity.acceptor(certificates)?;
                    peers.spawn(serve_guest(
                        socket, acceptor, self.guests.subscribe(), self.api.clone(),
                        self.session_id.clone(), self.game_address,
                    ));
                }
            }
        }
    }
}

async fn serve_guest(
    socket: TcpStream,
    acceptor: tokio_rustls::TlsAcceptor,
    mut roster: watch::Receiver<HostPulse>,
    api: Arc<Coordination>,
    session_id: String,
    game_address: std::net::SocketAddr,
) -> Result<(), String> {
    socket.set_nodelay(true).map_err(io_error)?;
    let mut stream = timeout(DEADLINE, acceptor.accept(socket))
        .await
        .map_err(io_error)?
        .map_err(io_error)?;
    let cert = stream
        .get_ref()
        .1
        .peer_certificates()
        .and_then(|certs| certs.first())
        .map(transport::presented_certificate)
        .ok_or("Missing guest certificate")?;
    let (guest_id, seat) = {
        let current = roster.borrow();
        let guest = current
            .guests
            .iter()
            .find(|guest| guest.status == "Accepted" && guest.certificate.as_ref() == Some(&cert))
            .ok_or("Guest is no longer admitted")?;
        (guest.id.clone(), guest.seat.ok_or("Missing seat")?)
    };
    rpc::<Value>(
        &api,
        json!({"action":"claim","sessionId":session_id,"guestId":guest_id,"certificate":cert}),
    )
    .await?;
    let result = async {
        let mut game = timeout(DEADLINE, TcpStream::connect(game_address))
            .await
            .map_err(io_error)?
            .map_err(io_error)?;
        game.set_nodelay(true).map_err(io_error)?;
        stream.write_all(&[ADMITTED]).await.map_err(io_error)?;
        stream.flush().await.map_err(io_error)?;
        timeout(
            DEADLINE,
            transport::forward_reserved_hello(&mut stream, &mut game, seat),
        )
        .await
        .map_err(io_error)?
        .map_err(io_error)?;
        let forward = transport::bridge(&mut stream, &mut game);
        tokio::pin!(forward);
        loop {
            let expires = {
                let pulse = roster.borrow_and_update();
                pulse
                    .guests
                    .iter()
                    .find(|guest| guest.id == guest_id && guest.certificate.as_ref() == Some(&cert))
                    .and_then(|guest| guest.lease_expires_at)
                    .map(|guest| guest.min(pulse.lease_expires_at))
            };
            let Some(remaining) = expires.and_then(|expiry| (expiry - Utc::now()).to_std().ok())
            else {
                return Ok(());
            };
            tokio::select! {
                biased;
                changed = roster.changed() => if changed.is_err() { return Ok(()); },
                _ = tokio::time::sleep(remaining.min(Duration::from_secs(30))) => return Ok(()),
                result = &mut forward => return result.map_err(io_error),
            }
        }
    }
    .await;
    drop(stream);
    let _ = rpc::<Value>(
        &api,
        json!({"action":"release","sessionId":session_id,"guestId":guest_id,"certificate":cert}),
    )
    .await;
    result
}

#[tauri::command]
pub async fn shared_play_invite(username: String) -> Result<(), String> {
    host_action("invite", json!({"username":username})).await
}

#[tauri::command]
pub async fn shared_play_remove(guest_id: String) -> Result<(), String> {
    host_action("remove", json!({"guestId":guest_id})).await
}

async fn host_action(action: &str, fields: Value) -> Result<(), String> {
    let current = CURRENT.lock().await;
    let session = current
        .as_ref()
        .filter(|session| session.host && !session.task.is_finished())
        .ok_or("No active Shared Play host session.")?;
    let mut body = fields;
    body["action"] = json!(action);
    body["sessionId"] = json!(session.id);
    let _control = session.host_control.lock().await;
    rpc::<Value>(&session.api, body.clone()).await?;
    if action == "remove"
        && let Some(roster) = &session.guests
    {
        roster.send_modify(|pulse| {
            pulse
                .guests
                .retain(|guest| Some(guest.id.as_str()) != body["guestId"].as_str())
        });
    }
    Ok(())
}

#[tauri::command]
pub async fn shared_play_decline(session_id: String) -> Result<(), String> {
    let api = coordination()?;
    rpc::<Value>(&api, json!({"action":"decline","sessionId":session_id})).await?;
    Ok(())
}

#[tauri::command]
pub async fn shared_play_join(session_id: String) -> Result<(), String> {
    if !shared_play_preview_available() {
        return Err("Shared Play is unavailable on this build.".into());
    }
    let mut current = CURRENT.lock().await;
    if current.is_some() {
        return Err("Close the current Shared Play session first.".into());
    }
    let exe = stage().join("bin/streets_net.exe");
    let bytes = tokio::fs::read(&exe)
        .await
        .map_err(|_| "The Streets receiver is missing.")?;
    if hex::encode(Sha256::digest(bytes)) != RECEIVER_HASH {
        return Err("The staged Streets receiver does not match the verified build.".into());
    }
    let identity = Identity::new(false)?;
    let api = coordination()?;
    let endpoint: Endpoint = rpc(
        &api,
        json!({
            "action":"accept","sessionId":session_id,"certificate":identity.public_certificate(),
        }),
    )
    .await?;
    let task_api = api.clone();
    let task_session = session_id.clone();
    let task = tokio::spawn(async move {
        let result = run_receiver(&task_api, &task_session, identity, endpoint, exe).await;
        let _ = rpc::<Value>(
            &task_api,
            json!({"action":"leave","sessionId":task_session}),
        )
        .await;
        result
    });
    *current = Some(Session {
        id: session_id,
        host: false,
        api,
        guests: None,
        host_control: Arc::new(Mutex::new(())),
        task,
    });
    Ok(())
}

async fn run_receiver(
    api: &Coordination,
    session_id: &str,
    identity: Identity,
    endpoint: Endpoint,
    exe: PathBuf,
) -> Result<(), String> {
    if !private_address(endpoint.address) || !(1..=3).contains(&endpoint.seat) || endpoint.port == 0
    {
        return Err("Drop returned an invalid Shared Play connection.".into());
    }
    let address = SocketAddrV4::new(endpoint.address, endpoint.port);
    let connector = identity.connector(&endpoint.certificate)?;
    let host_name = rustls::pki_types::ServerName::try_from("localhost").map_err(io_error)?;
    // The host may need its next roster poll before it trusts this certificate.
    let mut remote = timeout(DEADLINE, async {
        loop {
            if let Ok(socket) = TcpStream::connect(address).await {
                socket.set_nodelay(true).map_err(io_error)?;
                if let Ok(mut stream) = connector.connect(host_name.clone(), socket).await
                    && stream
                        .get_ref()
                        .1
                        .peer_certificates()
                        .and_then(|certs| certs.first())
                        .is_some_and(|cert| {
                            transport::presented_certificate(cert) == endpoint.certificate
                        })
                    && stream
                        .read_u8()
                        .await
                        .is_ok_and(|marker| marker == ADMITTED)
                {
                    return Ok::<_, String>(stream);
                }
            }
            tokio::time::sleep(Duration::from_millis(300)).await;
        }
    })
    .await
    .map_err(|_| "Could not connect to the Shared Play host.")??;
    let listener = TcpListener::bind(SocketAddrV4::new(LOCAL, 0))
        .await
        .map_err(io_error)?;
    let mut receiver = Command::new(exe)
        .kill_on_drop(true)
        .args([
            "--join",
            &listener.local_addr().map_err(io_error)?.to_string(),
            "--slot",
            &endpoint.seat.to_string(),
        ])
        .spawn()
        .map_err(io_error)?;
    let (mut local, _) = timeout(DEADLINE, listener.accept())
        .await
        .map_err(io_error)?
        .map_err(io_error)?;
    local.set_nodelay(true).map_err(io_error)?;
    drop(listener);
    let mut pulse = interval(PULSE);
    let forward = tokio::io::copy_bidirectional(&mut remote, &mut local);
    tokio::pin!(forward);
    loop {
        tokio::select! {
            result = &mut forward => {
                result.map_err(io_error)?;
                return Err("The Shared Play connection ended.".into());
            }
            result = receiver.wait() => return result.map(|_| ()).map_err(io_error),
            _ = pulse.tick() => {
                rpc::<Lease>(api, json!({"action":"guestPulse","sessionId":session_id})).await?;
            }
        }
    }
}

#[tauri::command]
pub async fn shared_play_stop() -> Result<(), String> {
    if let Some(session) = CURRENT.lock().await.take() {
        session.task.abort();
        let action = if session.host { "end" } else { "leave" };
        rpc::<Value>(
            &session.api,
            json!({"action":action,"sessionId":session.id}),
        )
        .await?;
    }
    Ok(())
}
