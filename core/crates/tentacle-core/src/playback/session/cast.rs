//! DIFFUSER sur une télé (Google Cast) : la même séance, un autre lecteur. Le flux se renégocie pour elle, à la même
//! position et avec les mêmes pistes ; le téléphone devient sa télécommande et raconte ce qu'elle fait, comme il racontait
//! le sien.
//!
//! La télé n'a ni notre session ni nos en-têtes : l'adresse porte sa clé, et doit être JOIGNABLE D'ELLE. Un Chromecast ne
//! résout ni un nom sans domaine (« nas ») ni un `.local` : l'adresse de Jellyfin d'abord, puis le relais du serveur.

use super::order::{PlayerLoad, PlayerStreamKind};
use super::seat::Seat;
use crate::context::CoreContext;
use crate::jellyfin::with_relay_api_key;
use crate::playback::device::cast_content_type;

/// Aucune adresse du flux n'est joignable depuis la télé.
pub(super) const UNREACHABLE: &str = "cast_unreachable";

/// Un hôte que la télé saura joindre : une adresse IP, ou un nom de domaine qui n'est pas mDNS.
fn reachable_host(host: &str) -> bool {
    let host = host.trim_matches(['[', ']']).to_ascii_lowercase();
    if host == "localhost" || host.starts_with("127.") || host == "::1" {
        return false;
    }
    let ipv4 = host.split('.').count() == 4 && host.split('.').all(|part| part.parse::<u8>().is_ok());
    ipv4 || host.contains(':') || (host.contains('.') && !host.ends_with(".local"))
}

/// L'hôte d'une adresse http(s), sans son port.
fn host_of(url: &str) -> Option<&str> {
    let rest = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://"))?;
    let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..end];
    if authority.starts_with('[') {
        return authority.find(']').map(|close| &authority[..=close]);
    }
    Some(authority.split(':').next().unwrap_or(authority)).filter(|host| !host.is_empty())
}

fn reachable(url: &str) -> bool {
    host_of(url).is_some_and(reachable_host)
}

/// La même ressource par le relais du serveur Tentacle, s'il y en a un.
fn by_the_relay(context: &CoreContext, url: &str) -> Option<String> {
    let session = context.session.current()?;
    let server = session.server.as_ref()?;
    let jellyfin = context.jellyfin().ok()?;
    let path = url.strip_prefix(jellyfin.access().base_url.as_str())?;
    let relayed = format!("{}/api/jellyfin{path}", server.server_url);
    Some(with_relay_api_key(&relayed, server.token.as_deref()?))
}

/// L'adresse que la télé saura joindre ; `None` : aucune.
fn for_the_tv(context: &CoreContext, url: &str) -> Option<String> {
    if reachable(url) {
        return Some(url.to_owned());
    }
    by_the_relay(context, url).filter(|relayed| reachable(relayed))
}

/// Le flux, réécrit pour la télé : ses adresses, et ce qu'il sert (elle choisit son lecteur d'après lui).
pub(super) fn load_for_the_tv(
    context: &CoreContext,
    mut load: PlayerLoad,
    container: Option<&str>,
) -> Option<PlayerLoad> {
    load.url = for_the_tv(context, &load.url)?;
    load.poster_url = load.poster_url.and_then(|url| for_the_tv(context, &url));
    // Un sous-titre qu'elle ne peut pas lire n'empêche pas le film.
    load.files.retain_mut(|file| match for_the_tv(context, &file.url) {
        Some(url) => {
            file.url = url;
            true
        }
        None => false,
    });
    let direct = load.kind == PlayerStreamKind::File;
    load.content_type = Some(cast_content_type(direct, container).to_owned());
    Some(load)
}

impl Seat {
    /// Une télé prend la main, ou la rend. À son retour, le téléphone reprend en pause, là où elle en était.
    pub(super) fn cast(&self, active: bool) {
        let at = self.with(|session| {
            if session.engine.cast == active || session.kept.is_some() {
                return None;
            }
            session.engine.cast = active;
            session.join_paused = !active;
            session.load.is_some().then(|| session.resting_place())
        });
        if let Some(at) = at.flatten() {
            self.reopen(at);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tv_joins_an_address_or_a_real_name() {
        for host in ["192.168.1.20", "jellyfin.example.org", "[fd00::1]"] {
            assert!(reachable_host(host), "{host}");
        }
        for host in ["localhost", "127.0.0.1", "[::1]", "nas", "jellyfin.local"] {
            assert!(!reachable_host(host), "{host}");
        }
    }

    #[test]
    fn the_host_is_read_without_its_port_nor_its_path() {
        assert_eq!(host_of("http://192.168.1.20:8096/Videos/x?a=1"), Some("192.168.1.20"));
        assert_eq!(host_of("https://jf.example.org"), Some("jf.example.org"));
        assert_eq!(host_of("http://[fd00::1]:8096/x"), Some("[fd00::1]"));
        assert_eq!(host_of("/chemin"), None);
    }
}
