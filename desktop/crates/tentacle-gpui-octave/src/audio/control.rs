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

/// Les options d'une instance audio ; `silent` : le banc muet (`video::silent`). Celles de la coquille CEF
/// (`music/audio_options.cpp` › `audioInstanceOptions`) : un cache BORNÉ (48 Mio devant, 16 derrière — le
/// défaut de mpv en garde 150 + 50 par platine), ni configuration ni scripts de l'utilisateur, ni ytdl, ni
/// sous-titres, pochette ou piste audio voisines cherchées. Seul écart : `keep-open=no` (la fin d'un titre
/// se lit à `idle-active`, `desktop_events.rs`).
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
        ("demuxer-max-bytes", "48MiB"),
        ("demuxer-max-back-bytes", "16MiB"),
        ("demuxer-readahead-secs", "20"),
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
        // Le filtre de MESURE du niveau (la houle d'Octave le lit) : il ne touche pas au son.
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
