//! LES OPTIONS DE mpv SUR UN TÉLÉPHONE, une seule liste pour l'iPhone et Android. Ce qui tient à la plateforme (la sortie
//! d'image et de son, le décodage matériel, les certificats, les polices) reste au natif, qui pose celles-ci après les siennes.
//! Le bureau a les siennes (`tentacle-gpui-player/src/video/options.rs`), nées de ses mesures.
//!
//! La réserve : 30 s d'avance, sous 128 Mio, et 32 Mio derrière — 160 au pire. Avant, 256 Mio devant, sans borne en
//! secondes : mpv allait toujours jusqu'au bout, et prêtait à l'arrière ce que l'avance n'employait pas. Le bureau se contente
//! de 64 Mio devant parce qu'il a, en plus, une réserve sur le disque ; un téléphone n'en a pas, et son réseau varie.

/// L'avance, en secondes de film (`cache-secs`) : cache allumé, c'est elle qui borne.
const AHEAD_SECONDS: &str = "30";
const AHEAD_BYTES: &str = "128MiB";
const BEHIND_BYTES: &str = "32MiB";

const OPTIONS: &[(&str, &str)] = &[
    // La dernière image reste : la suite se décide ici, pas chez mpv.
    ("keep-open", "yes"),
    ("idle", "yes"),
    // Une source entrelacée (MPEG-2) se désentrelace quand le flux le dit.
    ("deinterlace", "auto"),
    ("hwdec-software-fallback", "yes"),
    ("cache", "yes"),
    ("cache-secs", AHEAD_SECONDS),
    ("demuxer-readahead-secs", AHEAD_SECONDS),
    ("demuxer-max-bytes", AHEAD_BYTES),
    ("demuxer-max-back-bytes", BEHIND_BYTES),
    ("demuxer-donate-buffer", "no"),
    // Se remplir avant la première image ; le flux dit de combien (`PlayerLoad.reserveSeconds`).
    ("cache-pause-initial", "yes"),
    ("cache-pause-wait", "10"),
    // Un flux coupé se reprend, huit fois au plus. La dernière valeur porte une virgule, le séparateur de la liste : la forme
    // `%n%` de mpv (longueur, puis la chaîne) la protège ; `\,` et `-append` sont refusés (mesuré sur les deux téléphones).
    ("network-timeout", "30"),
    (
        "stream-lavf-o",
        "reconnect=1,reconnect_streamed=1,reconnect_on_network_error=1,reconnect_delay_max=5,reconnect_max_retries=8,reconnect_on_http_error=%7%4xx,5xx",
    ),
    ("demuxer-lavf-o", "probesize=10000000,analyzeduration=10000000"),
    ("tls-verify", "yes"),
    // Les sous-titres à part s'ajoutent par un ordre ; les styles d'un ASS sont respectés.
    ("sub-auto", "no"),
    ("sub-scale-with-window", "no"),
    ("sub-use-margins", "no"),
    ("subs-fallback", "yes"),
    ("sub-vsfilter-bidi-compat", "yes"),
    // Le cache d'images de libass grossit sinon d'une réplique à l'autre, jusqu'à 192 Mio en fin de film.
    ("sub-bitmap-max-size", "32"),
    // Aucun script, rien de ce que mpv ferait de lui-même à l'écran.
    ("load-scripts", "no"),
    ("scripts", ""),
    ("load-auto-profiles", "no"),
    // Son nom a changé d'une version de mpv à l'autre ; celui qu'il ne connaît pas, il l'ignore.
    ("load-console", "no"),
    ("load-osd-console", "no"),
    ("load-stats-overlay", "no"),
    ("load-select", "no"),
    ("load-positioning", "no"),
    ("load-commands", "no"),
    ("ytdl", "no"),
    ("osc", "no"),
    ("osd-level", "0"),
    ("osd-bar", "no"),
    ("input-default-bindings", "no"),
    ("input-vo-keyboard", "no"),
    ("user-agent", "Tentacle TV Mobile"),
    ("audio-client-name", "Tentacle TV"),
    ("force-media-title", "Tentacle TV"),
];

/// Les options d'un cœur de mpv sur un téléphone, dans l'ordre où elles se posent.
pub fn handheld_core_options() -> &'static [(&'static str, &'static str)] {
    OPTIONS
}

#[cfg(test)]
mod tests {
    use super::*;

    fn value(name: &str) -> Option<&'static str> {
        OPTIONS
            .iter()
            .find(|(known, _)| *known == name)
            .map(|(_, value)| *value)
    }

    #[test]
    fn the_reserve_is_counted_in_seconds_under_a_ceiling() {
        assert_eq!(value("cache-secs"), Some("30"));
        assert_eq!(value("demuxer-donate-buffer"), Some("no"));
        assert_eq!(
            (value("demuxer-max-bytes"), value("demuxer-max-back-bytes")),
            (Some("128MiB"), Some("32MiB"))
        );
    }

    #[test]
    fn an_option_is_set_once() {
        let mut names: Vec<&str> = OPTIONS.iter().map(|(name, _)| *name).collect();
        let count = names.len();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), count);
    }

    #[test]
    fn the_value_with_a_comma_says_its_length() {
        let list = value("stream-lavf-o").unwrap_or_default();
        let protected = list.rsplit_once("=%7%").map(|(_, value)| value);
        assert_eq!(protected.map(str::len), Some(7), "{list}");
    }
}
