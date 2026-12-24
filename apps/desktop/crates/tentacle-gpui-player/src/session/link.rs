//! LE DÉBIT DU LIEN, su sans faire attendre une lecture : le dernier connu pour CE serveur et CE réseau, gardé d'un
//! lancement à l'autre. La règle qui choisit la qualité ne change pas (`cap_for_bitrate`, moteur) : seul le moment de
//! la mesure change (`aside.rs`). Jamais mesuré ici : `None`, et le film part dans sa qualité d'origine.
//!
//! Gardé sur l'appareil, une ligne par lien : `<réseau> <serveur> <bits/s>`. Le réseau, c'est le début de notre
//! adresse locale — la maison, le bureau, le téléphone en partage ne se confondent pas ; rien n'est envoyé.

use std::net::UdpSocket;

use gpui::App;
use tentacle_gpui_kit::device;

const KEY: &str = "tentacle_player_links";
const SERVER_KEY: &str = "tentacle_server_url";
/// Les liens gardés ; le plus ancien s'en va.
const KEPT: usize = 8;

/// Notre adresse, telle que la prendrait une connexion sortante ; un `connect` UDP n'envoie rien.
fn network() -> String {
    let local = UdpSocket::bind("0.0.0.0:0").and_then(|socket| {
        socket.connect("192.0.2.1:9")?;
        socket.local_addr()
    });
    local.map_or_else(|_| "?".to_owned(), |address| network_of(&address.ip().to_string()))
}

/// `192.168.1.23` → `192.168.1`.
fn network_of(address: &str) -> String {
    address
        .rsplit_once('.')
        .map_or(address, |(network, _)| network)
        .to_owned()
}

fn link(cx: &App) -> String {
    let server = device::get(SERVER_KEY, cx).unwrap_or_default();
    format!("{} {}", network(), server.split_whitespace().next().unwrap_or("?"))
}

fn read(text: &str, link: &str) -> Option<f64> {
    text.lines()
        .filter_map(|line| line.rsplit_once(' '))
        .find(|(known, _)| *known == link)
        .and_then(|(_, bps)| bps.parse::<f64>().ok())
        .filter(|bps| bps.is_finite() && *bps > 0.0)
}

fn written(text: &str, link: &str, bps: f64) -> String {
    let others = text.lines().filter(|line| {
        line.rsplit_once(' ')
            .is_some_and(|(known, _)| known != link && !known.is_empty())
    });
    std::iter::once(format!("{link} {bps:.0}"))
        .chain(others.map(str::to_owned))
        .take(KEPT)
        .collect::<Vec<_>>()
        .join("\n")
}

/// Ce que devient le débit connu. Prise seule, la mesure le remplace ; prise pendant que le film se chargeait, elle
/// compte ce qu'il recevait, à peu près : elle peut l'augmenter, jamais le baisser — un film qui cale s'en charge.
fn settled(known: Option<f64>, measured: f64, alone: bool) -> f64 {
    match known {
        Some(known) if !alone => known.max(measured),
        _ => measured,
    }
}

/// Le dernier débit connu de ce lien, en bits/s.
pub(super) fn known(cx: &App) -> Option<f64> {
    read(&device::get(KEY, cx)?, &link(cx))
}

/// Une mesure vient de finir. `alone` : rien d'autre ne passait sur le lien.
pub(super) fn learn(measured: f64, alone: bool, cx: &App) {
    if measured.is_finite() && measured > 0.0 {
        let link = link(cx);
        let text = device::get(KEY, cx).unwrap_or_default();
        let bps = settled(read(&text, &link), measured, alone);
        device::set(KEY, &written(&text, &link, bps), cx);
    }
}

/// Combien de secondes de film se chargent avant qu'il parte. mpv montre la première image, puis la FIGE jusque-là :
/// quinze secondes d'un gros fichier se comptent en secondes d'attente. Sur un lien qui porte largement le film, deux
/// suffisent ; un lien juste, ou inconnu, garde ses quinze — comme toute reprise après une panne sèche. Un saut hors de
/// la réserve attend de même.
pub(super) fn start_reserve(link_bps: Option<f64>, film_bps: Option<f64>) -> f64 {
    match (link_bps, film_bps) {
        (Some(link), Some(film)) if link >= film * 2.0 => 2.0,
        (Some(link), Some(film)) if link >= film * 1.3 => 6.0,
        _ => FULL_RESERVE,
    }
}

/// La réserve d'une reprise après une panne sèche (`video/options.rs`).
pub(super) const FULL_RESERVE: f64 = 15.0;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_is_known_by_its_network_and_its_server() {
        let text = written("", "192.168.1 http://a", 80e6);
        let text = written(&text, "10.0.0 http://a", 6e6);
        assert_eq!(read(&text, "192.168.1 http://a"), Some(80e6));
        assert_eq!(read(&text, "10.0.0 http://a"), Some(6e6));
        assert_eq!(read(&text, "10.0.0 http://b"), None);
        // Remesuré : une seule ligne par lien.
        let text = written(&text, "10.0.0 http://a", 9e6);
        assert_eq!((read(&text, "10.0.0 http://a"), text.lines().count()), (Some(9e6), 2));
        // Illisible : rien.
        assert_eq!(read("10.0.0 http://a beaucoup", "10.0.0 http://a"), None);
    }

    #[test]
    fn only_the_last_links_are_kept() {
        let text = (0..20).fold(String::new(), |text, n| written(&text, &format!("10.0.{n} s"), 1e6));
        assert_eq!(text.lines().count(), KEPT);
        assert_eq!(read(&text, "10.0.19 s"), Some(1e6));
        assert_eq!(read(&text, "10.0.0 s"), None);
    }

    #[test]
    fn a_shared_measure_never_lowers_what_is_known() {
        assert_eq!(settled(None, 9e6, false), 9e6);
        assert_eq!(settled(Some(20e6), 9e6, false), 20e6);
        assert_eq!(settled(Some(20e6), 45e6, false), 45e6);
        assert_eq!(settled(Some(20e6), 9e6, true), 9e6);
    }

    #[test]
    fn a_wide_link_starts_the_film_at_once() {
        assert_eq!(start_reserve(Some(200e6), Some(25e6)), 2.0);
        assert_eq!(start_reserve(Some(35e6), Some(25e6)), 6.0);
        assert_eq!(start_reserve(Some(26e6), Some(25e6)), 15.0);
        assert_eq!(start_reserve(None, Some(25e6)), 15.0);
        assert_eq!(start_reserve(Some(200e6), None), 15.0);
    }

    #[test]
    fn the_network_is_the_start_of_the_address() {
        assert_eq!(network_of("192.168.1.23"), "192.168.1");
        assert_eq!(network_of("::1"), "::1");
    }
}
