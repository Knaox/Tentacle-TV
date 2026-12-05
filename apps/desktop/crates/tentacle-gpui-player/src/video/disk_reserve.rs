//! La RÉSERVE SUR DISQUE, appliquée (M-3) : la règle est au moteur
//! (`tentacle_core::playback::engines::disk_reserve` — dix minutes d'avance au lieu de trente
//! secondes, sans reprendre de mémoire : mpv range les paquets dans un fichier du cache du profil,
//! la mémoire n'en garde que la fiche) ; ici, ce que chaque ouverture pose, et la veille du fichier.
//!
//! - À CHAQUE ouverture (`settle`, appelé par `Player::load` : une option de mpv survit au
//!   fichier) : `cache-on-disk`, son dossier, et l'avance en secondes (`cache-secs`,
//!   `demuxer-readahead-secs`) — celle que la séance a comptée d'après le débit du flux
//!   (`load::open_options`), trente secondes si la réserve reste en mémoire. Les plafonds d'octets
//!   (`reserve.rs` : 64 Mio devant, 8 à 32 derrière) ne changent pas : sur disque ils bornent les
//!   FICHES des paquets (jamais atteints avant l'avance en secondes), en mémoire les paquets
//!   eux-mêmes — la mémoire d'une lecture ne peut donc pas dépasser le budget d'avant.
//! - EN LECTURE (`Inner::watch_reserve`, à chaque `demuxer-cache-state`) : le fichier ne fait que
//!   grandir ; à son plafond, ou si le disque se remplit, mpv cesse d'y écrire (`cache-on-disk=no`
//!   en direct : les paquets suivants restent en mémoire, sous le budget d'octets) — sans coupure.
//! - Le fichier n'a pas de nom (mpv le délie à sa création : le système le reprend à la fermeture
//!   du flux, et à la mort du processus) ; sous Windows, où un fichier ouvert ne se délie pas, mpv
//!   le supprime à la fermeture et `hooks::set_cache_dir` balaie au lancement ce qu'un plantage a laissé.
//! - L'aperçu des cartes n'y passe jamais (son lecteur n'est pas un `Player`).

use std::path::Path;

use tentacle_core::playback::engines::disk_reserve::{self as rule, Plan};

use super::disk_free::free_bytes;
use super::inner::Inner;
use super::mpv::{Node, trace};
use crate::contract::{LoadRequest, StreamKind};

const ON_DISK: &str = "cache-on-disk";
const DIR: &str = "demuxer-cache-dir";
const UNLINK: &str = "demuxer-cache-unlink-files";
/// Les deux bornes de l'avance en secondes : `cache-secs` l'emporte quand la réserve est active.
pub(crate) const AHEAD: [&str; 2] = ["cache-secs", "demuxer-readahead-secs"];
/// La place libre du disque ne se relit qu'à chaque tranche écrite (octets).
const PROBE_STEP: u64 = 128 * 1024 * 1024;

/// La veille du fichier d'une lecture : son plafond, et la taille à la dernière mesure du disque.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Watch {
    ceiling: u64,
    probed_at: u64,
}

impl Watch {
    /// Le fichier peut-il encore grandir ? `state` : le `demuxer-cache-state` de mpv ; `free` : la
    /// place libre du disque, lue seulement à chaque tranche écrite.
    fn keeps_writing(&mut self, state: &Node, free: impl FnOnce() -> Option<u64>) -> bool {
        let Some(file) = state.f64("file-cache-bytes").filter(|bytes| *bytes >= 0.0) else {
            return true;
        };
        let file = file as u64;
        let free = if file >= self.probed_at + PROBE_STEP {
            self.probed_at = file;
            free()
        } else {
            None
        };
        rule::keeps_writing(file, self.ceiling, free)
    }
}

/// Un flux du réseau ? Un titre gardé (`Local`) et tout chemin du disque sont déjà sur le disque.
fn is_local(request: &LoadRequest) -> bool {
    request.kind == StreamKind::Local || !(request.url.starts_with("http://") || request.url.starts_with("https://"))
}

fn set(options: &mut Vec<(String, String)>, name: &str, value: String) {
    match options.iter_mut().find(|(known, _)| known == name) {
        Some(option) => option.1 = value,
        None => options.push((name.to_owned(), value)),
    }
}

/// Pose dans `request.engine_options` la réserve de CETTE ouverture ; rend la veille du fichier
/// quand elle passe par le disque. `dir` : le dossier de la réserve (`None` : aucun cache posé) ;
/// `free_bytes` : la place libre de son disque.
pub(crate) fn settle(request: &mut LoadRequest, dir: Option<&str>, free_bytes: Option<u64>) -> Option<Watch> {
    let plan = rule::plan(is_local(request), dir.is_some(), free_bytes);
    let options = &mut request.engine_options;
    // L'avance que la séance a comptée d'après le débit ; sans elle (page d'essai, banc) : débit inconnu.
    let wanted = options
        .iter()
        .find(|(name, _)| name == AHEAD[0])
        .map_or_else(|| rule::ahead_seconds(None).to_string(), |(_, value)| value.clone());
    let (on_disk, ahead, watch) = match (plan, dir) {
        (Plan::Disk { file_ceiling_bytes }, Some(dir)) => {
            set(options, DIR, dir.to_owned());
            if cfg!(windows) {
                set(options, UNLINK, "whendone".to_owned());
            }
            let watch = Watch {
                ceiling: file_ceiling_bytes,
                probed_at: 0,
            };
            ("yes", wanted, Some(watch))
        }
        _ => ("no", rule::MEMORY_AHEAD_S.to_string(), None),
    };
    set(options, ON_DISK, on_disk.to_owned());
    for name in AHEAD {
        set(options, name, ahead.clone());
    }
    watch
}

/// La réserve d'une ouverture, d'après le dossier posé par l'app et la place de son disque.
pub(crate) fn settle_for_app(request: &mut LoadRequest) -> Option<Watch> {
    let dir = crate::hooks::reserve_dir();
    let free = dir.and_then(|dir| free_bytes(Path::new(dir)));
    let mut watch = settle(request, dir, free);
    // Banc : un plafond réduit (`TENTACLE_BENCH_RESERVE_CEILING_MIB`), pour éprouver la bascule en
    // mémoire sans écrire seize Gio.
    let bench_ceiling = crate::hooks::bench_var("TENTACLE_BENCH_RESERVE_CEILING_MIB")
        .and_then(|value| value.to_str().and_then(|text| text.parse::<u64>().ok()));
    if let (Some(watch), Some(mib)) = (watch.as_mut(), bench_ceiling) {
        watch.ceiling = mib * 1024 * 1024;
    }
    trace::line(
        "reserve",
        || serde_json::json!({ "disk": watch.is_some(), "ceiling": watch.map(|w| w.ceiling), "free": free }),
    );
    watch
}

impl Inner {
    /// À chaque état de la réserve : au plafond du fichier, ou le disque rempli, mpv cesse d'écrire
    /// — la suite en mémoire, sous le budget d'octets, jusqu'au fichier suivant.
    pub(crate) fn watch_reserve(&mut self, name: &str, state: &Node) {
        let Some(watch) = self.reserve_watch.as_mut().filter(|_| name == "demuxer-cache-state") else {
            return;
        };
        let dir = crate::hooks::reserve_dir();
        if watch.keeps_writing(state, || dir.and_then(|dir| free_bytes(Path::new(dir)))) {
            return;
        }
        self.reserve_watch = None;
        if let Some(core) = &self.core {
            core.set(ON_DISK, "no");
            for name in AHEAD {
                core.set(name, &rule::MEMORY_AHEAD_S.to_string());
            }
        }
        let file = state.f64("file-cache-bytes").unwrap_or(0.0);
        eprintln!(
            "[lecteur] réserve : fichier à {:.1} Gio, la suite en mémoire",
            file / (1024.0 * 1024.0 * 1024.0)
        );
        trace::line("reserve", || serde_json::json!({ "disk": false, "fileBytes": file }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GIB: u64 = 1024 * 1024 * 1024;

    fn stream(url: &str, kind: StreamKind, options: &[(&str, &str)]) -> LoadRequest {
        LoadRequest {
            url: url.into(),
            kind,
            engine_options: options
                .iter()
                .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
                .collect(),
            ..Default::default()
        }
    }

    fn value<'a>(request: &'a LoadRequest, name: &str) -> Option<&'a str> {
        let mut found = request.engine_options.iter().filter(|(known, _)| known == name);
        let value = found.next().map(|(_, value)| value.as_str());
        assert!(found.next().is_none(), "{name} posé deux fois");
        value
    }

    #[test]
    fn a_network_stream_goes_to_disk_with_the_ahead_its_session_counted() {
        let mut request = stream(
            "https://jf/Videos/1/stream.mkv",
            StreamKind::Progressive,
            &[
                ("cache-secs", "600"),
                ("demuxer-readahead-secs", "600"),
                ("demuxer-max-back-bytes", "33554432"),
            ],
        );
        let watch = settle(&mut request, Some("/profil/cache/mpv-reserve"), Some(135 * GIB));
        assert_eq!(watch.map(|watch| watch.ceiling), Some(rule::FILE_CEILING_BYTES));
        assert_eq!(value(&request, "cache-on-disk"), Some("yes"));
        assert_eq!(value(&request, "demuxer-cache-dir"), Some("/profil/cache/mpv-reserve"));
        assert_eq!(value(&request, "cache-secs"), Some("600"));
        assert_eq!(value(&request, "demuxer-readahead-secs"), Some("600"));
        // Le budget d'octets de la séance n'est pas touché.
        assert_eq!(value(&request, "demuxer-max-back-bytes"), Some("33554432"));
        // Une ouverture qui n'a rien compté (page d'essai) : l'avance d'un débit inconnu.
        let mut bare = stream("http://banc/film.mkv", StreamKind::Hls, &[]);
        assert!(settle(&mut bare, Some("/cache"), Some(135 * GIB)).is_some());
        assert_eq!(value(&bare, "cache-secs"), Some("300"));
    }

    #[test]
    fn a_file_of_the_device_a_missing_folder_or_a_full_disk_stay_in_memory() {
        let options = [("cache-secs", "600"), ("demuxer-readahead-secs", "600")];
        let cases = [
            (
                stream("/gardes/film.mkv", StreamKind::Local, &options),
                Some("/cache"),
                Some(135 * GIB),
            ),
            // Un chemin du disque ouvert sans dire son genre (la page d'essai).
            (
                stream("/Users/x/mire.mkv", StreamKind::Hls, &options),
                Some("/cache"),
                Some(135 * GIB),
            ),
            (
                stream("https://jf/a.mkv", StreamKind::Progressive, &options),
                None,
                None,
            ),
            (
                stream("https://jf/a.mkv", StreamKind::Progressive, &options),
                Some("/cache"),
                Some(9 * GIB),
            ),
            (
                stream("https://jf/a.mkv", StreamKind::Progressive, &options),
                Some("/cache"),
                None,
            ),
        ];
        for (mut request, dir, free) in cases {
            assert_eq!(settle(&mut request, dir, free), None, "{}", request.url);
            // Posé à « non » à chaque fois : une option de mpv survit au fichier d'avant.
            assert_eq!(value(&request, "cache-on-disk"), Some("no"));
            assert_eq!(value(&request, "cache-secs"), Some("30"));
            assert_eq!(value(&request, "demuxer-readahead-secs"), Some("30"));
            assert_eq!(value(&request, "demuxer-cache-dir"), None);
        }
    }

    #[test]
    fn the_watch_stops_the_file_at_its_ceiling_and_probes_the_disk_by_steps() {
        let state = |bytes: f64| Node::Map(vec![("file-cache-bytes".into(), Node::Double(bytes))]);
        let mut watch = Watch {
            ceiling: 4 * GIB,
            probed_at: 0,
        };
        let never = || -> Option<u64> { panic!("le disque ne se sonde pas avant une tranche") };
        // Sans fichier (réserve en mémoire, état d'avant le premier paquet) : rien à arrêter.
        assert!(watch.keeps_writing(&Node::Map(Vec::new()), never));
        assert!(watch.keeps_writing(&state(-1.0), never));
        assert!(watch.keeps_writing(&state(1024.0), never));
        // Une tranche écrite : le disque est sondé, une fois ; il a de la place.
        assert!(watch.keeps_writing(&state(PROBE_STEP as f64), || Some(100 * GIB)));
        assert!(watch.keeps_writing(&state(PROBE_STEP as f64 + 1.0), never));
        // Le disque s'est rempli : on s'arrête bien avant le plafond.
        assert!(!watch.keeps_writing(&state(2.0 * PROBE_STEP as f64), || Some(GIB)));
        // Le plafond, disque large ou place inconnue.
        let mut watch = Watch {
            ceiling: 4 * GIB,
            probed_at: 4 * GIB,
        };
        assert!(!watch.keeps_writing(&state(4.0 * GIB as f64), never));
    }
}
