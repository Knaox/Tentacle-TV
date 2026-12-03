//! Les options du cœur d'APERÇU : celles du lecteur, avec une réserve à la taille d'un aperçu —
//! 10 s d'avance, 32 Mio au plus, rien gardé derrière —, la première image sans attendre la
//! réserve, et le décodage matériel en COPIE (l'image est rendue en mémoire, puis peinte par GPUI).

/// Le décodage d'un aperçu : matériel avec recopie (le rendu en mémoire ne lit pas une image
/// restée dans la carte graphique), sinon logiciel — une bande-annonce reste légère.
///
/// `auto-copy-safe` n'essaie QUE la liste blanche de mpv (`hwdec_autoprobe_info`, `vd_lavc.c`) :
/// sous Linux, `vaapi-copy` (et `nvdec-copy`, absent de notre chaîne) — jamais `vulkan-copy`, que
/// le pilote NVIDIA décode FAUX en H.264 (`hardware_decoding.rs`). Mesuré le 3 déc. 2026, épreuve
/// `preview-decoder` du banc, RTX 5090 : `Looking at hwdec h264-vaapi-copy… Could not create
/// device` puis le logiciel (`hwdec-current no`). Ne jamais y nommer Vulkan, et rejouer l'épreuve
/// à chaque montée de mpv (sa liste blanche peut changer).
fn hwdec() -> &'static str {
    if cfg!(target_os = "macos") {
        "videotoolbox-copy"
    } else {
        "auto-copy-safe"
    }
}

/// Les fils du décodage LOGICIEL d'un aperçu. D'office, mpv en prend un par cœur, et chacun garde
/// ses images : un H.264 1080p tenait +138 Mio (PSS) sur seize cœurs, +61 avec quatre, +53 avec
/// deux — sans une image perdue ni un point de processeur de plus (12 % d'un cœur ; 25 % à
/// 20 Mbit/s). Quatre : la marge d'un processeur modeste. Sans effet sur le décodage matériel.
const SOFTWARE_THREADS: &str = "4";

pub fn preview_options() -> Vec<(&'static str, &'static str)> {
    let own: &[(&str, &str)] = &[
        ("hwdec", hwdec()),
        ("vd-lavc-threads", SOFTWARE_THREADS),
        ("cache-secs", "10"),
        ("demuxer-readahead-secs", "10"),
        ("demuxer-max-bytes", "32MiB"),
        ("demuxer-max-back-bytes", "0"),
        ("cache-pause-initial", "no"),
        ("keep-open", "yes"),
        // Le cadre de la carte est REMPLI (recadré), jamais de bandes : la référence fait `cover`.
        ("panscan", "1.0"),
        // La sortie est notre rendu en mémoire : ni Vulkan, ni contexte graphique.
        ("vo", "libmpv"),
    ];
    let mut options: Vec<_> = crate::video::init_options(crate::hooks::silent())
        .into_iter()
        .filter(|(name, _)| *name != "gpu-api" && !own.iter().any(|(mine, _)| mine == name))
        .collect();
    options.extend_from_slice(own);
    options
}

#[cfg(test)]
mod tests {
    use super::*;

    fn value(options: &[(&'static str, &'static str)], name: &str) -> Option<&'static str> {
        options.iter().find(|(key, _)| *key == name).map(|(_, value)| *value)
    }

    #[test]
    fn a_preview_renders_in_memory_with_a_small_reserve_and_no_wait() {
        let options = preview_options();
        assert_eq!(value(&options, "vo"), Some("libmpv"));
        assert_eq!(value(&options, "gpu-api"), None);
        assert_eq!(value(&options, "cache-secs"), Some("10"));
        assert_eq!(value(&options, "demuxer-max-bytes"), Some("32MiB"));
        assert_eq!(value(&options, "cache-pause-initial"), Some("no"));
        assert_eq!(value(&options, "panscan"), Some("1.0"));
        let mut names: Vec<&str> = options.iter().map(|(name, _)| *name).collect();
        let count = names.len();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), count, "aucune option posée deux fois");
    }

    #[test]
    fn a_preview_never_asks_for_vulkan_decoding() {
        // Vulkan Video du pilote NVIDIA rend des images FAUSSES en H.264, copie comprise.
        let hwdec = value(&preview_options(), "hwdec").expect("hwdec posé");
        assert!(!hwdec.contains("vulkan"), "{hwdec}");
        assert!(matches!(hwdec, "auto-copy-safe" | "videotoolbox-copy"), "{hwdec}");
    }

    #[test]
    fn a_preview_decodes_in_software_on_few_threads() {
        assert_eq!(value(&preview_options(), "vd-lavc-threads"), Some("4"));
    }

    #[test]
    fn a_preview_copies_hardware_frames_back() {
        let hwdec = value(&preview_options(), "hwdec").expect("hwdec posé");
        assert!(
            hwdec.contains("copy"),
            "le rendu en mémoire ne lit pas une image restée dans la carte"
        );
    }
}
