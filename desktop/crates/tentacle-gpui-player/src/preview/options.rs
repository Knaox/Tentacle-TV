//! Les options du cœur d'APERÇU : celles du lecteur, avec une réserve à la taille d'un aperçu —
//! 10 s d'avance, 32 Mio au plus, rien gardé derrière —, la première image sans attendre la
//! réserve, et le décodage matériel en COPIE (l'image est rendue en mémoire, puis peinte par GPUI).

/// Le décodage d'un aperçu : matériel avec recopie (le rendu en mémoire ne lit pas une image
/// restée dans la carte graphique), sinon logiciel — une bande-annonce reste légère.
fn hwdec() -> &'static str {
    if cfg!(target_os = "macos") {
        "videotoolbox-copy"
    } else {
        "auto-copy-safe"
    }
}

pub fn preview_options() -> Vec<(&'static str, &'static str)> {
    let own: &[(&str, &str)] = &[
        ("hwdec", hwdec()),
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
    fn a_preview_copies_hardware_frames_back() {
        let hwdec = value(&preview_options(), "hwdec").expect("hwdec posé");
        assert!(
            hwdec.contains("copy"),
            "le rendu en mémoire ne lit pas une image restée dans la carte"
        );
    }
}
