//! LE DÉBIT DU LIEN, su sans faire attendre une lecture : le dernier connu pour CE serveur et CE réseau, gardé d'un
//! lancement à l'autre. La règle qui choisit la qualité ne change pas (`cap_for_bitrate`) : seul le moment de la mesure
//! change (`aside`). Jamais mesuré ici : `None`, et le film part dans sa qualité d'origine.
//!
//! Gardé sur l'appareil, une ligne par lien : `<réseau> <serveur> <bits/s>`. Le réseau, c'est le début de l'adresse
//! locale (`host::DatagramProbe::local_address`) : la maison, le bureau, le téléphone en partage ne se confondent pas ;
//! rien n'est envoyé.

use crate::context::CoreContext;

/// ⚠️ La clé et son format traversent : le bureau les écrit depuis la 1.60.0.
const KEY: &str = "tentacle_player_links";
const SERVER_KEY: &str = "tentacle_server_url";
/// Les liens gardés ; le plus ancien s'en va.
const KEPT: usize = 8;

/// La réserve d'une reprise après une panne sèche, en secondes de film.
pub(super) const FULL_RESERVE: f64 = 15.0;

/// `192.168.1.23` → `192.168.1`.
fn network_of(address: &str) -> &str {
    address.rsplit_once('.').map_or(address, |(network, _)| network)
}

async fn link(context: &CoreContext) -> String {
    let address = context.host.datagrams.as_ref().and_then(|probe| probe.local_address());
    let server = context.services.store.get(SERVER_KEY).await.ok().flatten();
    let server = server.as_deref().and_then(|server| server.split_whitespace().next());
    format!(
        "{} {}",
        address.as_deref().map_or("?", network_of),
        server.unwrap_or("?")
    )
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
pub(super) async fn known(context: &CoreContext) -> Option<f64> {
    let text = context.services.store.get(KEY).await.ok().flatten()?;
    read(&text, &link(context).await)
}

/// Une mesure vient de finir. `alone` : rien d'autre ne passait sur le lien.
pub(super) async fn learn(context: &CoreContext, measured: f64, alone: bool) {
    if !measured.is_finite() || measured <= 0.0 {
        return;
    }
    let link = link(context).await;
    let text = context.services.store.get(KEY).await.ok().flatten().unwrap_or_default();
    let bps = settled(read(&text, &link), measured, alone);
    // Un stockage indisponible : la mesure vaut pour cette lecture, elle se refera.
    let _ = context.services.store.set(KEY, &written(&text, &link, bps)).await;
}

/// Combien de secondes de film se chargent avant qu'il parte. Le lecteur montre la première image, puis la FIGE
/// jusque-là : quinze secondes d'un gros fichier se comptent en secondes d'attente. Sur un lien qui porte largement le
/// film, deux suffisent ; un lien juste, ou inconnu, garde ses quinze — comme toute reprise après une panne sèche. Un
/// saut hors de la réserve attend de même.
pub(super) fn start_reserve(link_bps: Option<f64>, film_bps: Option<f64>) -> f64 {
    match (link_bps, film_bps) {
        (Some(link), Some(film)) if link >= film * 2.0 => 2.0,
        (Some(link), Some(film)) if link >= film * 1.3 => 6.0,
        _ => FULL_RESERVE,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::testing::TestHost;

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
    fn the_line_the_desktop_wrote_is_read_back_and_kept() {
        let host = TestHost::new();
        host.datagrams.set_local_address("192.168.1.23");
        host.platform.set_item("tentacle_server_url", "http://salon:3000");
        host.platform.set_item(
            "tentacle_player_links",
            "192.168.1 http://salon:3000 80000000\n10.0.0 http://salon:3000 6000000",
        );
        let context = host.context();
        assert_eq!(host.block_on(known(&context)), Some(80e6));
        host.block_on(learn(&context, 95e6, true));
        assert_eq!(
            host.platform.item("tentacle_player_links").as_deref(),
            Some("192.168.1 http://salon:3000 95000000\n10.0.0 http://salon:3000 6000000")
        );
        host.datagrams.set_local_address("172.20.10.4");
        assert_eq!(host.block_on(known(&context)), None, "un autre réseau n'a pas ce débit");
    }
}
