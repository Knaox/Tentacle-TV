//! L'UDP de l'hôte natif (mobile, TV, bureau) : la diffusion de la découverte
//! de Jellyfin (`session::discovery`), par une socket de tokio — la même sur
//! iOS, tvOS, Android, macOS, Windows et Linux.
//!
//! Une diffusion vers 255.255.255.255 : Jellyfin répond à l'adresse de
//! l'émetteur. ⚠️ iOS exige l'autorisation « réseau local » de l'utilisateur
//! (et, pour la diffusion, le droit `com.apple.developer.networking.multicast`
//! accordé par Apple). Sans ce droit, l'app iOS ne diffuse RIEN (`UdpProbe::offered`) : l'envoi
//! échouerait de toute façon, après avoir fait poser une question à l'utilisateur. La découverte le dit
//! (`networkSearched: false`), montre les serveurs déjà connus, et l'adresse se tape.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::rc::Rc;
use std::time::Duration;

use async_trait::async_trait;
use tentacle_core::host::{Datagram, DatagramProbe, TransportError};
use tokio::net::UdpSocket;
use tokio::time::{Instant, timeout_at};

/// Des lectures en échec à la suite : la socket ne rendra plus rien.
const MAX_READ_FAILURES: u32 = 8;

/// Une adresse de documentation : s'y « connecter » choisit la route par défaut, et n'envoie rien.
const ROUTE_PROBE: Ipv4Addr = Ipv4Addr::new(192, 0, 2, 1);

pub struct UdpProbe;

impl UdpProbe {
    /// La diffusion là où l'app en a le droit. iOS : à rendre le jour où Apple accorde le droit
    /// multicast (décision 8 du chantier mobile, demande de Damien en cours).
    pub fn offered() -> Option<Rc<dyn DatagramProbe>> {
        (!cfg!(target_os = "ios")).then(|| Rc::new(Self) as Rc<dyn DatagramProbe>)
    }
}

#[async_trait(?Send)]
impl DatagramProbe for UdpProbe {
    async fn broadcast(
        &self,
        port: u16,
        payload: &[u8],
        listen_ms: u32,
        max_replies: usize,
    ) -> Result<Vec<Datagram>, TransportError> {
        let socket = UdpSocket::bind(SocketAddr::from((Ipv4Addr::UNSPECIFIED, 0)))
            .await
            .map_err(|_| TransportError::Other)?;
        socket.set_broadcast(true).map_err(|_| TransportError::Other)?;
        socket
            .send_to(payload, SocketAddr::from((Ipv4Addr::BROADCAST, port)))
            .await
            .map_err(|_| TransportError::Unreachable)?;
        Ok(collect(&socket, listen_ms, max_replies).await)
    }

    /// La question en diffusion ET à chaque adresse du /24 de l'appareil : derrière un pont Docker,
    /// seule la question envoyée à la machine reçoit sa réponse (mesuré le 24/11, `session::rapid`).
    /// Sur un réseau privé seulement ; un envoi vers une adresse vide échoue sans gêner.
    async fn sweep(
        &self,
        port: u16,
        payload: &[u8],
        listen_ms: u32,
        max_replies: usize,
    ) -> Result<Vec<Datagram>, TransportError> {
        let socket = UdpSocket::bind(SocketAddr::from((Ipv4Addr::UNSPECIFIED, 0)))
            .await
            .map_err(|_| TransportError::Other)?;
        socket.set_broadcast(true).map_err(|_| TransportError::Other)?;
        let mut sent = socket
            .send_to(payload, SocketAddr::from((Ipv4Addr::BROADCAST, port)))
            .await
            .is_ok();
        if let Some(local) = local_private_ipv4().await {
            let [a, b, c, own] = local.octets();
            for host in (1..=254_u8).filter(|host| *host != own) {
                sent |= socket
                    .send_to(payload, SocketAddr::from((Ipv4Addr::new(a, b, c, host), port)))
                    .await
                    .is_ok();
            }
        }
        if !sent {
            return Err(TransportError::Unreachable);
        }
        Ok(collect(&socket, listen_ms, max_replies).await)
    }

    /// Une socket UDP « connectée » donne l'adresse de la route par défaut sans rien émettre.
    fn local_address(&self) -> Option<String> {
        let socket = std::net::UdpSocket::bind(SocketAddr::from((Ipv4Addr::UNSPECIFIED, 0))).ok()?;
        socket.connect(SocketAddr::from((ROUTE_PROBE, 9))).ok()?;
        Some(socket.local_addr().ok()?.ip().to_string())
    }
}

/// L'adresse IPv4 de l'appareil sur sa route par défaut, si elle est privée. Une socket UDP
/// « connectée » la donne sans rien émettre.
async fn local_private_ipv4() -> Option<Ipv4Addr> {
    let probe = UdpSocket::bind(SocketAddr::from((Ipv4Addr::UNSPECIFIED, 0)))
        .await
        .ok()?;
    probe.connect(SocketAddr::from((ROUTE_PROBE, 9))).await.ok()?;
    match probe.local_addr().ok()?.ip() {
        IpAddr::V4(address) if address.is_private() => Some(address),
        _ => None,
    }
}

/// Écoute les réponses jusqu'à l'échéance.
async fn collect(socket: &UdpSocket, listen_ms: u32, max_replies: usize) -> Vec<Datagram> {
    let deadline = Instant::now() + Duration::from_millis(u64::from(listen_ms));
    let mut replies = Vec::new();
    // Un octet de plus que le plus long accepté : une réponse tronquée se voit.
    let mut buffer = vec![0_u8; 4_097];
    let mut failures = 0;
    while replies.len() < max_replies && failures < MAX_READ_FAILURES {
        match timeout_at(deadline, socket.recv_from(&mut buffer)).await {
            Ok(Ok((length, from))) => replies.push(Datagram {
                from: from.ip().to_string(),
                payload: buffer[..length].to_vec(),
            }),
            // Une lecture en échec (ICMP d'un voisin) n'arrête pas l'écoute… à moins qu'elles se suivent.
            Ok(Err(_)) => failures += 1,
            Err(_) => break,
        }
    }
    replies
}
