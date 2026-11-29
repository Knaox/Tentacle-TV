//! Les TEMPS de la mini-carte — `previewMotion.ts`, `previewActions.css`, `cardPreview.css`.
//!
//! UNE transition porte tout (`TitleCard::mini`, linéaire en temps) ; ce qu'on en lit suit les
//! durées et les courbes de la feuille : l'opacité d'abord (140 ms, linéaire), la taille ensuite
//! (340 ms, `--ease-out`), le bandeau et le son après elle (160 ms de retard, 220 ms). La sortie
//! rend la mini-carte à sa carte en 220 ms ; son bandeau part plus vite (110 ms).
use std::time::Duration;

/// `PREVIEW_ENTER_MS`.
const ENTER_GROW_MS: f32 = 340.0;
/// `PREVIEW_ENTER_FADE_MS`.
const ENTER_FADE_MS: f32 = 140.0;
/// `PREVIEW_CONTENT_DELAY_MS`, puis 220 ms.
const CONTENT_DELAY_MS: f32 = 160.0;
const CONTENT_FADE_MS: f32 = 220.0;
/// Le bandeau qui s'en va (110 ms, linéaire).
const CONTENT_OUT_MS: f32 = 110.0;
/// `PREVIEW_EXIT_MS`.
const EXIT_MS: f32 = 220.0;

/// L'entrée entière : jusqu'au bandeau posé.
pub const ENTER: Duration = Duration::from_millis(380);
pub const EXIT: Duration = Duration::from_millis(220);
/// Le fondu de la vidéo sur l'image fixe (`.card-preview-video`, 360 ms).
pub const VIDEO_FADE: Duration = Duration::from_millis(360);

/// Où en est la mini-carte.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MiniPhase {
    /// Sa taille : 0 = sa carte, 1 = sa place.
    pub grow: f32,
    /// Son opacité.
    pub fade: f32,
    /// L'opacité de son bandeau et de son bouton du son.
    pub content: f32,
}

impl MiniPhase {
    /// `progress` : l'avancée LINÉAIRE de la transition (0 rangée, 1 montrée) ; `entering` : elle
    /// va vers « montrée ». `ease` : `--ease-out`.
    pub fn of(progress: f32, entering: bool, ease: impl Fn(f32) -> f32) -> Self {
        let progress = progress.clamp(0.0, 1.0);
        if entering {
            let elapsed = progress * ENTER.as_secs_f32() * 1000.0;
            return Self {
                grow: ease((elapsed / ENTER_GROW_MS).clamp(0.0, 1.0)),
                fade: (elapsed / ENTER_FADE_MS).clamp(0.0, 1.0),
                content: ease(((elapsed - CONTENT_DELAY_MS) / CONTENT_FADE_MS).clamp(0.0, 1.0)),
            };
        }
        let gone = 1.0 - progress;
        let left = 1.0 - ease(gone);
        Self {
            grow: left,
            fade: left,
            content: (1.0 - gone * EXIT_MS / CONTENT_OUT_MS).clamp(0.0, 1.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_fades_in_first_then_grows_then_shows_its_panel() {
        let line = |t: f32| t;
        let start = MiniPhase::of(0.0, true, line);
        assert_eq!((start.grow, start.fade, start.content), (0.0, 0.0, 0.0));
        // À 140 ms : opaque, encore petite, bandeau pas commencé.
        let early = MiniPhase::of(140.0 / 380.0, true, line);
        assert!((early.fade - 1.0).abs() < 1e-4 && early.grow < 0.5 && early.content == 0.0);
        let end = MiniPhase::of(1.0, true, line);
        assert_eq!((end.grow, end.fade), (1.0, 1.0));
        assert!((end.content - 1.0).abs() < 1e-4);
    }

    #[test]
    fn it_gives_itself_back_to_its_card() {
        let line = |t: f32| t;
        let leaving = MiniPhase::of(0.5, false, line);
        assert!((leaving.grow - 0.5).abs() < 1e-4 && leaving.content == 0.0);
        let gone = MiniPhase::of(0.0, false, line);
        assert_eq!((gone.grow, gone.fade, gone.content), (0.0, 0.0, 0.0));
    }
}
