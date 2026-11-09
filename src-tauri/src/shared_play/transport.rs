use std::{io, sync::Arc, time::Duration};

use base64::{Engine, engine::general_purpose::STANDARD};
use rcgen::{CertificateParams, ExtendedKeyUsagePurpose, KeyPair};
use rustls::{
    ClientConfig, RootCertStore, ServerConfig,
    pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer},
    server::WebPkiClientVerifier,
};
use tokio::{
    io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, split},
    time::{Instant, timeout_at},
};
use tokio_rustls::{TlsAcceptor, TlsConnector};

const INPUT_TIMEOUT: Duration = Duration::from_millis(500);
const STREETS_INPUT: u8 = 5;
const STREETS_KEYFRAME_REQUEST: u8 = 8;
const INPUT_SIZE: usize = 12;

pub struct Identity {
    certificate: CertificateDer<'static>,
    key: PrivateKeyDer<'static>,
}

impl Identity {
    pub fn new(server: bool) -> Result<Self, String> {
        let mut params = CertificateParams::new(vec!["localhost".to_owned()]).map_err(error)?;
        let now = time::OffsetDateTime::now_utc();
        params.not_before = now - time::Duration::minutes(1);
        params.not_after = now + time::Duration::hours(4);
        params.extended_key_usages = vec![if server {
            ExtendedKeyUsagePurpose::ServerAuth
        } else {
            ExtendedKeyUsagePurpose::ClientAuth
        }];
        let key = KeyPair::generate().map_err(error)?;
        let certificate = params.self_signed(&key).map_err(error)?.der().clone();
        let key = PrivatePkcs8KeyDer::from(key.serialize_der()).into();
        Ok(Self { certificate, key })
    }

    pub fn public_certificate(&self) -> String {
        STANDARD.encode(&self.certificate)
    }

    pub fn acceptor<'a>(
        &self,
        guest_certificates: impl Iterator<Item = &'a str>,
    ) -> Result<TlsAcceptor, String> {
        let mut roots = RootCertStore::empty();
        for cert in guest_certificates {
            roots.add(decode_certificate(cert)?).map_err(error)?;
        }
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let verifier =
            WebPkiClientVerifier::builder_with_provider(Arc::new(roots), provider.clone())
                .build()
                .map_err(error)?;
        let mut config = ServerConfig::builder_with_provider(provider)
            .with_protocol_versions(&[&rustls::version::TLS13])
            .map_err(error)?
            .with_client_cert_verifier(verifier)
            .with_single_cert(vec![self.certificate.clone()], self.key.clone_key())
            .map_err(error)?;
        config.send_tls13_tickets = 0;
        Ok(TlsAcceptor::from(Arc::new(config)))
    }

    pub fn connector(&self, host_certificate: &str) -> Result<TlsConnector, String> {
        let mut roots = RootCertStore::empty();
        roots
            .add(decode_certificate(host_certificate)?)
            .map_err(error)?;
        let mut config =
            ClientConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
                .with_protocol_versions(&[&rustls::version::TLS13])
                .map_err(error)?
                .with_root_certificates(roots)
                .with_client_auth_cert(vec![self.certificate.clone()], self.key.clone_key())
                .map_err(error)?;
        config.resumption = rustls::client::Resumption::disabled();
        Ok(TlsConnector::from(Arc::new(config)))
    }
}

fn decode_certificate(encoded: &str) -> Result<CertificateDer<'static>, String> {
    STANDARD
        .decode(encoded)
        .map(CertificateDer::from)
        .map_err(error)
}

fn error(value: impl std::fmt::Display) -> String {
    value.to_string()
}

pub fn presented_certificate(certificate: &CertificateDer<'_>) -> String {
    STANDARD.encode(certificate)
}

// Streets frames start with a little-endian payload length and a message type.
// Limit the legacy hello before allocating, then replace the untrusted seat.
pub async fn forward_reserved_hello(
    guest: &mut (impl AsyncRead + AsyncWrite + Unpin),
    game: &mut (impl AsyncRead + AsyncWrite + Unpin),
    seat: u8,
) -> io::Result<()> {
    let mut header = [0; 5];
    guest.read_exact(&mut header).await?;
    let length = u32::from_le_bytes([header[0], header[1], header[2], header[3]]) as usize;
    if header[4] != 1 || !(5..=128).contains(&length) || !(1..=3).contains(&seat) {
        return Err(invalid_handshake());
    }
    let mut hello = [0; 128];
    guest.read_exact(&mut hello[..length]).await?;
    hello[4] = seat;
    game.write_all(&header).await?;
    game.write_all(&hello[..length]).await?;
    let mut welcome = [0; 6];
    game.read_exact(&mut welcome).await?;
    if welcome != [1, 0, 0, 0, 2, seat] {
        return Err(invalid_handshake());
    }
    guest.write_all(&welcome).await?;
    guest.flush().await
}

fn invalid_handshake() -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        "Streets could not open the reserved seat",
    )
}

pub async fn bridge(
    guest: &mut (impl AsyncRead + AsyncWrite + Unpin),
    game: &mut (impl AsyncRead + AsyncWrite + Unpin),
) -> io::Result<()> {
    let (mut guest_input, mut guest_media) = split(guest);
    let (mut game_media, mut game_input) = split(game);
    tokio::select! {
        biased;
        result = forward_inputs(&mut guest_input, &mut game_input) => result,
        result = forward_media(&mut game_media, &mut guest_media) => result,
    }
}

async fn forward_inputs(
    guest: &mut (impl AsyncRead + Unpin),
    game: &mut (impl AsyncWrite + Unpin),
) -> io::Result<()> {
    let mut message = [0; 5 + INPUT_SIZE];
    let mut deadline = Instant::now() + INPUT_TIMEOUT;
    loop {
        let input = timeout_at(deadline, async {
            guest.read_exact(&mut message[..5]).await?;
            let length = u32::from_le_bytes([message[0], message[1], message[2], message[3]]);
            let input = match (message[4], length as usize) {
                (STREETS_INPUT, INPUT_SIZE) => true,
                (STREETS_KEYFRAME_REQUEST, 0) => false,
                _ => {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "Invalid Streets input message",
                    ));
                }
            };
            let end = 5 + length as usize;
            guest.read_exact(&mut message[5..end]).await?;
            game.write_all(&message[..end]).await?;
            Ok::<_, io::Error>(input)
        })
        .await
        .map_err(|_| {
            io::Error::new(
                io::ErrorKind::TimedOut,
                "Streets stopped receiving controller input",
            )
        })??;
        if input {
            deadline = Instant::now() + INPUT_TIMEOUT;
        }
    }
}

async fn forward_media(
    game: &mut (impl AsyncRead + Unpin),
    guest: &mut (impl AsyncWrite + Unpin),
) -> io::Result<()> {
    let mut buffer = [0; 16 * 1024];
    loop {
        let read = game.read(&mut buffer).await?;
        if read == 0 {
            return Ok(());
        }
        guest.write_all(&buffer[..read]).await?;
        guest.flush().await?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustls::pki_types::ServerName;
    use tokio::io::duplex;

    #[tokio::test]
    async fn mutual_tls_opens_only_the_reserved_seat() {
        let host = Identity::new(true).unwrap();
        let guest = Identity::new(false).unwrap();
        let guest_cert = guest.public_certificate();
        let acceptor = host.acceptor(std::iter::once(guest_cert.as_str())).unwrap();
        let connector = guest.connector(&host.public_certificate()).unwrap();
        let (host_socket, guest_socket) = duplex(8192);
        let (host_stream, guest_stream) = tokio::join!(
            acceptor.accept(host_socket),
            connector.connect(ServerName::try_from("localhost").unwrap(), guest_socket),
        );
        let mut host_stream = host_stream.unwrap();
        let mut guest_stream = guest_stream.unwrap();
        let (mut proxy_game, mut real_game) = duplex(1024);

        let (bridged, (), ()) = tokio::join!(
            forward_reserved_hello(&mut host_stream, &mut proxy_game, 1),
            async {
                let hello = [5, 0, 0, 0, 1, 1, 0, 0, 0, 3];
                guest_stream.write_all(&hello).await.unwrap();
                guest_stream.flush().await.unwrap();
                let mut received = [0; 6];
                guest_stream.read_exact(&mut received).await.unwrap();
                assert_eq!(received, [1, 0, 0, 0, 2, 1]);
            },
            async {
                let mut received = [0; 10];
                real_game.read_exact(&mut received).await.unwrap();
                assert_eq!(received, [5, 0, 0, 0, 1, 1, 0, 0, 0, 1]);
                real_game.write_all(&[1, 0, 0, 0, 2, 1]).await.unwrap();
            },
        );
        bridged.unwrap();
    }

    #[tokio::test]
    async fn refuses_a_fallback_seat_from_the_game() {
        let (mut proxy_guest, mut guest) = duplex(1024);
        let (mut proxy_game, mut game) = duplex(1024);
        let (bridged, (), ()) = tokio::join!(
            forward_reserved_hello(&mut proxy_guest, &mut proxy_game, 1),
            async {
                guest
                    .write_all(&[5, 0, 0, 0, 1, 1, 0, 0, 0, 1])
                    .await
                    .unwrap()
            },
            async {
                game.read_exact(&mut [0; 10]).await.unwrap();
                game.write_all(&[1, 0, 0, 0, 2, 2]).await.unwrap();
            },
        );
        assert_eq!(bridged.unwrap_err().kind(), io::ErrorKind::InvalidData);
    }

    #[tokio::test]
    async fn rejects_a_guest_without_the_admitted_key() {
        let host = Identity::new(true).unwrap();
        let admitted = Identity::new(false).unwrap().public_certificate();
        let stranger = Identity::new(false).unwrap();
        let acceptor = host.acceptor(std::iter::once(admitted.as_str())).unwrap();
        let connector = stranger.connector(&host.public_certificate()).unwrap();
        let (host_socket, guest_socket) = duplex(8192);
        let (host_stream, _) = tokio::join!(
            acceptor.accept(host_socket),
            connector.connect(ServerName::try_from("localhost").unwrap(), guest_socket),
        );
        assert!(host_stream.is_err());
    }

    #[tokio::test]
    async fn a_keyframe_request_cannot_keep_stale_input_active() {
        let (mut guest_stream, mut guest) = duplex(1024);
        let (mut game_stream, mut game) = duplex(1024);
        let mut input = [0; 5 + INPUT_SIZE];
        input[..5].copy_from_slice(&[12, 0, 0, 0, STREETS_INPUT]);
        input[6] = 0x10; // A held
        guest.write_all(&input).await.unwrap();
        guest
            .write_all(&[0, 0, 0, 0, STREETS_KEYFRAME_REQUEST])
            .await
            .unwrap();

        let (result, ()) =
            tokio::join!(forward_inputs(&mut guest_stream, &mut game_stream), async {
                let mut forwarded = [0; 5 + INPUT_SIZE];
                game.read_exact(&mut forwarded).await.unwrap();
                assert_eq!(forwarded, input);
                let mut request = [0; 5];
                game.read_exact(&mut request).await.unwrap();
                assert_eq!(request, [0, 0, 0, 0, STREETS_KEYFRAME_REQUEST]);
            });
        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::TimedOut);
    }
}
