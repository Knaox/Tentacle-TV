//! Les options d'un cœur de mpv pour la VIDÉO, posées avant son initialisation. Reprises du
//! bureau de référence (`buildMpvInitOptions`, `apps/web/src/hooks/mpvRuntime.ts`, et
//! `player.cpp` de la coquille CEF) : mpv n'est qu'un moteur — ni fenêtre, ni touche, ni
//! terminal ; aucune sortie vidéo tant qu'aucune surface n'est attachée.
//!
//! Trois choix qui pèsent, chacun payé une fois :
//! - **le décodage matériel est une LISTE** : `hwdec` n'est qu'un souhait, et une valeur seule
//!   dont l'import échoue fait retomber mpv sur le processeur, en silence (mpv#12675 : un Mac
//!   Intel qui chauffe). La liste essaie l'import direct puis la copie, jamais le logiciel
//!   sans le dire — `hwdec-current` (l'état du lecteur) dit ce qui a été pris ;
//! - **la réserve se compte en SECONDES** : 30 s d'avance, ce que la référence VISAIT — mais
//!   cache allumé, c'est `cache-secs` qui commande (`demuxer-readahead-secs` ne compte que
//!   s'il est plus grand), et son défaut est « sans fin » : mpv lisait devant lui jusqu'au
//!   plafond d'octets, 512 Mio chez la référence, quel que soit le film (mesuré le 14/11 : les
//!   120 s d'un film de 120 s). `cache-secs=30` tient la promesse ; le plafond d'octets n'est
//!   plus qu'un garde-fou pour les très gros débits. La réserve ARRIÈRE est plus courte que
//!   celle de la référence (32 Mio contre 75) : de la mémoire tenue pour un retour en arrière
//!   que le réseau sait resservir ;
//! - **un flux coupé se reprend** (reconnexions bornées de FFmpeg) et la lecture se REMPLIT
//!   avant la première image (`cache-pause-initial`) : jamais « l'image, puis un chargement ».

/// Le décodage matériel : le choix de l'appareil, par système (`crate::hardware_decoding`).
fn hwdec() -> &'static str {
    crate::hardware_decoding::mpv_hwdec_value()
}

/// Les options d'initialisation, dans l'ordre où elles sont posées.
pub fn init_options(silent: bool) -> Vec<(&'static str, &'static str)> {
    let mut options = vec![
        ("config", "no"),
        ("terminal", "no"),
        ("idle", "yes"),
        ("force-window", "no"),
        ("input-default-bindings", "no"),
        ("input-vo-keyboard", "no"),
        ("input-media-keys", "no"),
        ("media-controls", "no"),
        // L'OSD de mpv ne dessine jamais : l'interface est à nous.
        ("osd-level", "0"),
        ("osd-bar", "no"),
        ("vo", "null"),
        ("gpu-api", "vulkan"),
        // HDR : l'espace cible demandé explicitement (la couche naît dans le bon espace).
        ("target-colorspace-hint", "yes"),
        ("hwdec", hwdec()),
        // Décodage matériel sur UN fil (0.41 en prenait quatre pour rien).
        ("hwdec-threads", "1"),
        ("keep-open", "yes"),
        // Saut à l'image clé par défaut (le saut exact casse les bords de segment d'un flux HLS).
        ("hr-seek", "default"),
        // La réserve : 30 s d'avance ; le plafond d'octets ne borne que les très gros débits.
        ("cache", "yes"),
        ("cache-secs", "30"),
        ("demuxer-readahead-secs", "30"),
        ("demuxer-max-bytes", "512MiB"),
        ("demuxer-max-back-bytes", "32MiB"),
        // Se remplir AVANT la première image, et repartir avec 15 s de marge après une coupure.
        ("cache-pause-initial", "yes"),
        ("cache-pause-wait", "15"),
        // Un flux coupé se reprend, huit fois au plus (sans borne, la destruction du lecteur
        // n'aboutissait jamais sur un flux invalidé).
        ("network-timeout", "30"),
        (
            "stream-lavf-o",
            "reconnect=1,reconnect_streamed=1,reconnect_on_network_error=1,reconnect_on_http_error=4xx\\,5xx,reconnect_delay_max=5,reconnect_max_retries=8",
        ),
        ("demuxer-lavf-o", "probesize=10000000,analyzeduration=10000000"),
        ("force-media-title", "Tentacle TV"),
        ("audio-client-name", "Tentacle TV"),
    ];
    if cfg!(all(target_os = "macos", target_arch = "x86_64")) {
        // Mac Intel : libmpv rend par OpenGL (`surface/macos_gl.rs`), sans Vulkan — mpv refuserait
        // l'option dans son journal (sans effet, `vo=libmpv`) : elle ne se pose pas.
        options.retain(|(name, _)| *name != "gpu-api");
    }
    if nvidia_driver() {
        // NVIDIA : la file de CALCUL asynchrone coûte ~160 ms à la création du périphérique Vulkan
        // de mpv (550 → 400 ms, mesuré pour la coquille d'avant : `docs/LINUX-FENETRE-VIDEO.md`,
        // « Où va la seconde ») — le manuel de mpv conseille de la couper chez NVIDIA. Ce temps
        // GÈLE l'interface : le pilote tient un verrou du processus pendant la création, et le
        // rendu de GPUI l'attend. Zéro image perdue ou retardée en 4K HDR sans elle.
        options.push(("vulkan-async-compute", "no"));
    }
    if silent {
        // Banc muet : aucune sortie son, sourdine forcée.
        options.extend([("ao", "null"), ("mute", "yes")]);
    }
    options
}

/// Le pilote propriétaire de NVIDIA est-il chargé (Linux) ? Son module noyau le dit.
fn nvidia_driver() -> bool {
    cfg!(target_os = "linux") && std::path::Path::new("/sys/module/nvidia").exists()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn value(options: &[(&'static str, &'static str)], name: &str) -> Option<&'static str> {
        options.iter().find(|(key, _)| *key == name).map(|(_, value)| *value)
    }

    #[test]
    fn hardware_decoding_is_a_list_never_a_single_wish() {
        let options = init_options(false);
        let hwdec = value(&options, "hwdec").expect("hwdec posé");
        assert_ne!(hwdec, "auto", "une valeur seule retombe en logiciel sans le dire");
        #[cfg(target_os = "macos")]
        assert_eq!(hwdec, "videotoolbox,videotoolbox-copy");
        #[cfg(not(target_os = "macos"))]
        assert!(hwdec.contains("auto-safe"));
    }

    #[test]
    fn the_reserve_is_counted_in_seconds_under_a_byte_ceiling() {
        let options = init_options(false);
        assert_eq!(value(&options, "cache"), Some("yes"));
        // Cache allumé, c'est `cache-secs` qui borne l'avance : sans lui, tout le plafond d'octets.
        assert_eq!(value(&options, "cache-secs"), Some("30"));
        assert_eq!(value(&options, "demuxer-readahead-secs"), Some("30"));
        assert_eq!(value(&options, "demuxer-max-bytes"), Some("512MiB"));
        assert_eq!(value(&options, "demuxer-max-back-bytes"), Some("32MiB"));
        assert_eq!(value(&options, "cache-pause-initial"), Some("yes"));
    }

    #[test]
    fn a_bench_is_silent_and_an_option_is_set_once() {
        assert_eq!(value(&init_options(false), "ao"), None);
        let silent = init_options(true);
        assert_eq!(value(&silent, "ao"), Some("null"));
        assert_eq!(value(&silent, "mute"), Some("yes"));
        let mut names: Vec<&str> = silent.iter().map(|(name, _)| *name).collect();
        let count = names.len();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), count, "aucune option posée deux fois");
    }
}
