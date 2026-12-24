//! Le moteur audio d'Octave sur le bureau : libmpv SANS vidéo, sur la liaison de `lecteur`
//! (`tentacle_gpui_player::video::mpv`), repris par copie du bureau d'avant
//! (`ui/crates/tentacle-desktop/src/octave/`). Créer le moteur ne touche PAS à libmpv : ses cœurs
//! naissent à la première écoute. Au banc, la sortie est nulle (`hooks::silent`).

mod control;
mod deck;
mod desktop_audio;
mod desktop_events;
mod desktop_fade;
mod level;
pub mod port;
#[cfg(test)]
mod test_kit;

use std::rc::Rc;

use port::{AudioPort, AudioSink};

/// La fabrique du bureau : le moteur (ses cœurs mpv naîtront à la première écoute).
pub fn create(sink: AudioSink, cx: &mut gpui::App) -> Option<Rc<dyn AudioPort>> {
    desktop_audio::DesktopAudio::create(sink, cx).map(|engine| engine as Rc<dyn AudioPort>)
}

/// BANC SEULEMENT (`TENTACLE_OCTAVE_BENCH_TRACE` posée) : ce que le fondu fait, les ordres du moteur au port
/// et ses nouvelles, sur la sortie d'erreur — des lignes « octave-banc fondu … », sans adresse ni jeton.
pub(crate) fn bench_trace(line: impl FnOnce() -> String) {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let on = *ON.get_or_init(|| {
        tentacle_gpui_kit::bench::enabled() && std::env::var_os("TENTACLE_OCTAVE_BENCH_TRACE").is_some()
    });
    if on {
        eprintln!("octave-banc fondu {}", line());
    }
}
