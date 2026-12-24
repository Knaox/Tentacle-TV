//! Ce que le moteur audio d'Octave demande à libmpv : ses options à la
//! naissance, les propriétés qu'il observe, puis des commandes et des écritures
//! de propriétés. Un trait pour que les essais remplacent mpv par un témoin qui
//! retient la liste `http-header-fields` (`desktop_audio_tests.rs`).

use tentacle_gpui_player::video::mpv::MpvCore;

pub const OBSERVED: [&str; 6] = [
    "time-pos",
    "duration",
    "pause",
    "idle-active",
    "paused-for-cache",
    "playlist-pos",
];

/// La lecture d'avance d'une platine, en SECONDES de musique (L-6, vague 4L). Avec `cache=yes`, mpv lit
/// d'avance `max(demuxer-readahead-secs, cache-secs)` — et `cache-secs` vaut UNE HEURE d'office : chaque
/// titre entrait en entier dans le cache (jusqu'au plafond d'octets), et `prefetch-playlist` (qui ouvre le
/// suivant « dès que le courant est lu en entier ») chargeait aussitôt le suivant en entier lui aussi.
/// Mesuré sur macOS (FLAC à 490 kbit/s) : 34 Mo de paquets dans le tas du système en lecture, deux titres
/// entiers ; le double avec des FLAC ordinaires. Trente secondes tiennent une coupure du réseau bien plus
/// longue que celles d'une écoute, et le suivant ne s'ouvre plus que dans les trente dernières secondes.
pub const READAHEAD_SECS: &str = "30";

/// Le plafond d'octets devant : ne mord que sur un fichier lourd (24 bits / 192 kHz : ~14 s devant).
pub const AHEAD_BYTES: &str = "16MiB";

/// Ce qui reste DERRIÈRE la position (un retour en arrière servi sans réseau) : ~16 s d'un FLAC à 1 Mbit/s.
/// Un saut plus loin en arrière redemande le flux (rare en musique) ; le cache n'emprunte jamais ce budget
/// pour lire plus loin devant (`demuxer-donate-buffer=no`, comme le lecteur vidéo).
pub const BEHIND_BYTES: &str = "2MiB";

/// Les options d'une instance audio ; `silent` : le banc muet (`video::silent`). Celles de la coquille CEF
/// (`music/audio_options.cpp` › `audioInstanceOptions`) : un cache BORNÉ, ni configuration ni scripts de
/// l'utilisateur, ni ytdl, ni sous-titres, pochette ou piste audio voisines cherchées. Écarts : `keep-open=no`
/// (la fin d'un titre se lit à `idle-active`, `desktop_events.rs`) et le cache borné en SECONDES
/// (`READAHEAD_SECS`), plus seulement en octets.
pub fn options(silent: bool) -> Vec<(&'static str, &'static str)> {
    let mut options = vec![
        ("vo", "null"),
        ("vid", "no"),
        ("video", "no"),
        ("audio-display", "no"),
        ("idle", "yes"),
        ("keep-open", "no"),
        ("prefetch-playlist", "yes"),
        ("gapless-audio", "weak"),
        ("sid", "no"),
        ("audio-file-auto", "no"),
        ("cover-art-auto", "no"),
        ("cache", "yes"),
        ("cache-secs", READAHEAD_SECS),
        ("demuxer-readahead-secs", READAHEAD_SECS),
        ("demuxer-max-bytes", AHEAD_BYTES),
        ("demuxer-max-back-bytes", BEHIND_BYTES),
        ("demuxer-donate-buffer", "no"),
        ("cache-pause-initial", "no"),
        ("cache-pause-wait", "0.5"),
        ("network-timeout", "15"),
        ("volume-max", "100"),
        ("replaygain-clip", "yes"),
        ("input-default-bindings", "no"),
        ("input-vo-keyboard", "no"),
        ("terminal", "no"),
        ("msg-level", "all=warn"),
        ("load-scripts", "no"),
        ("ytdl", "no"),
        ("osc", "no"),
        ("config", "no"),
        ("force-window", "no"),
        ("audio-client-name", "Tentacle"),
        // Le filtre de MESURE du niveau (la houle de l'écoute le lit) : il ne touche pas au son.
        ("af", super::level::FILTER),
    ];
    if silent {
        options.extend([("ao", "null"), ("mute", "yes")]);
    }
    options
}

pub trait MpvControl {
    /// Commande asynchrone (`MpvCore::command`).
    fn command(&self, id: u64, args: &[&str]);
    /// Écriture asynchrone d'une propriété, en texte (`MpvCore::set`).
    fn set(&self, name: &str, value: &str);
    /// Lecture d'une propriété en texte (le niveau du son) ; un témoin d'essai n'en a pas.
    fn get(&self, _name: &str) -> Option<String> {
        None
    }
}

impl MpvControl for MpvCore {
    fn command(&self, id: u64, args: &[&str]) {
        MpvCore::command(self, id, args);
    }

    fn set(&self, name: &str, value: &str) {
        MpvCore::set(self, name, value);
    }

    fn get(&self, name: &str) -> Option<String> {
        MpvCore::get_string(self, name)
    }
}

/// Fait naître le cœur mpv d'une platine (0 ou 1) ; `None` : libmpv absente ou refusée.
pub type CoreFactory = Box<dyn Fn(usize) -> Option<Box<dyn MpvControl>>>;

#[cfg(test)]
mod tests {
    use super::options;

    fn value<'a>(options: &'a [(&str, &str)], name: &str) -> Option<&'a str> {
        options.iter().find(|(key, _)| *key == name).map(|(_, value)| *value)
    }

    /// L-6 : sans `cache-secs`, mpv lit UNE HEURE d'avance (le titre entier, puis le suivant préchargé).
    #[test]
    fn a_deck_reads_seconds_ahead_never_a_whole_track() {
        let options = options(false);
        let secs: f64 = value(&options, "cache-secs")
            .and_then(|v| v.parse().ok())
            .expect("cache-secs posé");
        assert!(
            (10.0..=60.0).contains(&secs),
            "lecture d'avance bornée en secondes : {secs}"
        );
        assert_eq!(value(&options, "demuxer-readahead-secs"), value(&options, "cache-secs"));
        assert_eq!(value(&options, "demuxer-donate-buffer"), Some("no"));
        assert_eq!(value(&options, "demuxer-max-back-bytes"), Some("2MiB"));
        assert_eq!(value(&options, "demuxer-max-bytes"), Some("16MiB"));
    }

    #[test]
    fn the_silent_bench_never_reaches_the_speakers() {
        let options = options(true);
        assert_eq!(value(&options, "ao"), Some("null"));
        assert_eq!(value(&options, "mute"), Some("yes"));
    }
}
