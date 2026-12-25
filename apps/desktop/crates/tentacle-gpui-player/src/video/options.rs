//! Les options d'un cœur de mpv pour la VIDÉO, posées avant son initialisation. Reprises du
//! bureau de référence (`buildMpvInitOptions`, `apps/web/src/hooks/mpvRuntime.ts`, et
//! `player.cpp` de la coquille CEF) : mpv n'est qu'un moteur — ni fenêtre, ni touche, ni
//! terminal ; aucune sortie vidéo tant qu'aucune surface n'est attachée.
//!
//! Cinq choix qui pèsent, chacun payé une fois :
//! - **le décodage matériel est une LISTE** : `hwdec` n'est qu'un souhait, et une valeur seule
//!   dont l'import échoue fait retomber mpv sur le processeur, en silence (mpv#12675 : un Mac
//!   Intel qui chauffe). La liste essaie l'import direct puis la copie, jamais le logiciel
//!   sans le dire — `hwdec-current` (l'état du lecteur) dit ce qui a été pris ;
//! - **la réserve a un BUDGET D'OCTETS** (`reserve.rs`) : 30 s d'avance au plus, sous 64 Mio,
//!   et 32 Mio derrière — 96 Mio au pire, quel que soit le film. Avant (512 Mio + 32, le choix
//!   de la référence), mpv PRÊTAIT à la réserve arrière tout ce que l'avance n'utilisait pas du
//!   plafond : toute lecture finissait par tenir 544 Mio, un film à 60 Mbit/s en 45 s ;
//! - **un flux coupé se reprend** (reconnexions bornées de FFmpeg) et la lecture se REMPLIT
//!   avant la première image (`cache-pause-initial`) : jamais « l'image, puis un chargement » ;
//! - **les shaders compilés se gardent sur le disque** (`gpu-shader-cache-dir`, dans le cache du
//!   profil) : sans dossier — `config=no` n'en donne aucun —, chaque lecture recompilait tout
//!   (glslang, puis le compilateur du pilote). Mesuré sous Linux (NVIDIA, 4K HDR) : 36 Mo de
//!   moins en lecture, 46 Mo privés de moins après l'arrêt ;
//! - **le cache des sous-titres texte est borné** (`sub-bitmap-max-size`) : celui de libass
//!   grossit sinon d'une réplique à l'autre, jusqu'à 192 Mio en fin de film.

use super::reserve;

/// Le plafond du cache d'images de libass, en Mo (`sub-bitmap-max-size` ; celui des compositions
/// en vaut la moitié).
const SUBTITLE_CACHE_MB: &str = "32";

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
        // La réserve : 30 s d'avance sous un budget d'octets, rien de prêté à l'arrière (`reserve.rs`).
        ("cache", "yes"),
        ("cache-secs", reserve::AHEAD_SECONDS),
        ("demuxer-readahead-secs", reserve::AHEAD_SECONDS),
        ("demuxer-max-bytes", reserve::AHEAD_BYTES),
        ("demuxer-max-back-bytes", reserve::BEHIND_BYTES),
        ("demuxer-donate-buffer", "no"),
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
        // Les sous-titres TEXTE : le cache d'images de libass borné à 32 Mo (et 16 pour ses
        // compositions, la moitié). D'office il monte à 128 + 64 Mio, une réplique après l'autre
        // (0,2 Mio pièce à la taille d'un écran 4K, mesuré le 3 déc. 2026) : un film entier finit
        // au plafond. Seules les répliques À L'ÉCRAN resservent ; les autres ne sont que du poids.
        ("sub-bitmap-max-size", SUBTITLE_CACHE_MB),
        ("force-media-title", "Tentacle TV"),
        ("audio-client-name", "Tentacle TV"),
    ];
    if cfg!(all(target_os = "macos", target_arch = "x86_64")) {
        // Mac Intel : libmpv rend par OpenGL (`surface/macos_gl.rs`), sans Vulkan — mpv refuserait
        // l'option dans son journal (sans effet, `vo=libmpv`) : elle ne se pose pas.
        options.retain(|(name, _)| *name != "gpu-api");
    }
    if let Some(dir) = crate::hooks::shader_cache_dir() {
        // Les shaders de libplacebo (SPIR-V et caches de pipelines du pilote), d'une lecture à l'autre.
        options.push(("gpu-shader-cache-dir", dir));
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

/// La lecture se fait-elle par le pilote propriétaire de NVIDIA (Linux) ? La carte de la page le
/// dit (`gpu_choice.rs`) ; tant qu'elle n'est pas connue, son module noyau chargé.
pub(super) fn nvidia_driver() -> bool {
    #[cfg(target_os = "linux")]
    return super::gpu_choice::nvidia().unwrap_or_else(|| std::path::Path::new("/sys/module/nvidia").exists());
    #[cfg(not(target_os = "linux"))]
    false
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
        assert_eq!(value(&options, "demuxer-max-bytes"), Some("64MiB"));
        assert_eq!(value(&options, "demuxer-max-back-bytes"), Some("32MiB"));
        // Sans cela, mpv prête à l'arrière ce que l'avance n'utilise pas : le budget ne tient plus.
        assert_eq!(value(&options, "demuxer-donate-buffer"), Some("no"));
        assert_eq!(value(&options, "cache-pause-initial"), Some("yes"));
    }

    #[test]
    fn the_subtitle_cache_is_bounded() {
        // D'office (0) : 128 Mio d'images + 64 de compositions, atteints en fin de film.
        let megabytes: u32 = value(&init_options(false), "sub-bitmap-max-size")
            .and_then(|text| text.parse().ok())
            .expect("un plafond posé");
        assert!((16..=48).contains(&megabytes), "{megabytes} Mo");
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
