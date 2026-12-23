//! L'APERÇU de la fin d'épisode (`NextEpisodePreview.tsx` dans `PreviewStage.tsx`, REC-45) : les
//! trois réglages « proposer la fiche », « montrer le décompte », « enchaîner » se ressemblent en
//! mots, pas à l'écran — on VOIT ce que chaque combinaison donne. La VRAIE carte « À suivre » du
//! lecteur (`playback::up_next_card`, au kit), posée sur une image de film sans image (trois encres
//! neutres en biais, sombres dans les DEUX thèmes), et la phrase qui dit ce qui va se passer.
//!
//! Le décompte de l'aperçu n'est pas celui du lecteur : il compte, arrive à zéro, marque une
//! pause (1,2 s) et recommence (`usePreviewCountdown`). Il ne bat que fiche ET décompte allumés,
//! et s'arrête avec la page (l'entité part avec ses documents).
use std::time::{Duration, Instant};

use gpui::{
    Context, IntoElement, ParentElement, Render, SharedString, Styled, Task, Window, div, linear_color_stop,
    linear_gradient, prelude::*, px, relative,
};
use tentacle_gpui_kit::playback::{UpNextCard, up_next_card};
use tentacle_gpui_kit::t;
use tentacle_gpui_kit::theme::{self, hex, hex_alpha};

/// Le temps mort entre deux passages — assez pour voir la fiche au repos.
const PAUSE: Duration = Duration::from_millis(1_200);
/// Le battement : la jauge du bouton avance par pas de 100 ms.
const TICK: Duration = Duration::from_millis(100);
/// `w-[460px] aspect-video`.
const STAGE_WIDTH: f32 = 460.0;

/// Les trois réglages et la durée, tels que l'aperçu les montre.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct NextShown {
    pub card: bool,
    pub countdown: bool,
    pub auto_play: bool,
    pub countdown_ms: f64,
}

/// `captionKey` : ce que la phrase doit dire, selon la combinaison.
fn caption_key(shown: NextShown) -> &'static str {
    match (shown.card, shown.countdown, shown.auto_play) {
        (false, _, _) => "previewNextCaptionOff",
        (true, false, _) => "previewNextCaptionCard",
        (true, true, true) => "previewNextCaptionAuto",
        (true, true, false) => "previewNextCaptionCountdown",
    }
}

pub(super) struct NextPreview {
    shown: Option<NextShown>,
    started: Instant,
    _tick: Option<Task<()>>,
}

impl NextPreview {
    pub(super) fn new() -> Self {
        Self {
            shown: None,
            started: Instant::now(),
            _tick: None,
        }
    }

    /// Replié : plus rien ne bat.
    pub(super) fn rest(&mut self) {
        self.shown = None;
        self._tick = None;
    }

    /// Les réglages du moment ; un changement repart d'un tour neuf.
    pub(super) fn show(&mut self, shown: NextShown, cx: &mut Context<Self>) {
        if self.shown == Some(shown) {
            return;
        }
        self.shown = Some(shown);
        self.started = Instant::now();
        self._tick = (shown.card && shown.countdown).then(|| {
            cx.spawn(async move |preview, cx| {
                loop {
                    cx.background_executor().timer(TICK).await;
                    if preview.update(cx, |_, cx| cx.notify()).is_err() {
                        break;
                    }
                }
            })
        });
        cx.notify();
    }
}

impl Render for NextPreview {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let Some(shown) = self.shown else {
            return div();
        };
        let counting = shown.card && shown.countdown;
        let total = Duration::from_secs_f64((shown.countdown_ms / 1000.0).max(0.0));
        let mut elapsed = self.started.elapsed();
        if counting && elapsed >= total + PAUSE {
            self.started = Instant::now();
            elapsed = Duration::ZERO;
        }
        let left = total.saturating_sub(elapsed).as_secs_f64().ceil() as i64;
        let play_label: SharedString = if counting {
            t!("player:playNowIn", seconds = left).into()
        } else {
            t!("player:playNow").into()
        };
        let fraction = counting.then(|| (elapsed.as_secs_f64() / total.as_secs_f64().max(0.001)).min(1.0) as f32);
        // Le décor : deux traits qui suggèrent une barre de lecture (rien à télécharger).
        let bar = div()
            .absolute()
            .left(px(24.0))
            .right(px(24.0))
            .bottom(px(16.0))
            .h(px(3.0))
            .rounded(theme::RADIUS_PILL)
            .bg(hex_alpha(0xFFFFFF, 0.15))
            .child(
                div()
                    .h_full()
                    .w(relative(2.0 / 3.0))
                    .rounded(theme::RADIUS_PILL)
                    .bg(hex_alpha(0xFFFFFF, 0.5)),
            );
        let card = shown.card.then(|| {
            let card = UpNextCard {
                title: format!(
                    "{} · {}",
                    t!("preferences:previewNextEpisodeLabel"),
                    t!("preferences:previewNextEpisodeTitle")
                )
                .into(),
                image: None,
                play_label,
                elapsed: fraction,
            };
            // Calée en bas à droite, à 24 (son haut sort du cadre, rogné, comme chez CEF).
            div().absolute().right(px(24.0)).bottom(px(24.0)).child(up_next_card(
                card,
                div().id("settings.upNext.preview.play"),
                div().id("settings.upNext.preview.close"),
            ))
        });
        // `linear-gradient(135deg, #303036 0%, #1B1B1E 55%, #0B0B0C 100%)` : deux arrêts ici.
        let stage = div()
            .relative()
            .flex_none()
            .w(px(STAGE_WIDTH))
            .h(px(STAGE_WIDTH * 9.0 / 16.0))
            .overflow_hidden()
            .rounded(theme::RADIUS_LG)
            .bg(linear_gradient(
                135.0,
                linear_color_stop(hex(0x303036), 0.0),
                linear_color_stop(hex(0x0B0B0C), 1.0),
            ))
            .child(bar)
            .children(card);
        let seconds = (shown.countdown_ms / 100.0).round() / 10.0;
        div()
            .mt(px(12.0))
            .flex()
            .flex_wrap()
            .items_start()
            .gap_x(px(16.0))
            .gap_y(px(8.0))
            .child(stage)
            .child(
                div()
                    .flex_1()
                    .min_w(px(176.0))
                    .max_w(px(322.0))
                    .text_size(px(13.0))
                    .line_height(px(21.125))
                    .text_color(theme::palette().text_tertiary)
                    .child(t!(&format!("preferences:{}", caption_key(shown)), seconds = seconds)),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::{NextShown, caption_key};

    fn shown(card: bool, countdown: bool, auto_play: bool) -> NextShown {
        NextShown {
            card,
            countdown,
            auto_play,
            countdown_ms: 10_000.0,
        }
    }

    #[test]
    fn the_caption_follows_the_three_settings() {
        assert_eq!(caption_key(shown(false, true, true)), "previewNextCaptionOff");
        assert_eq!(caption_key(shown(true, false, true)), "previewNextCaptionCard");
        assert_eq!(caption_key(shown(true, true, false)), "previewNextCaptionCountdown");
        assert_eq!(caption_key(shown(true, true, true)), "previewNextCaptionAuto");
    }
}
