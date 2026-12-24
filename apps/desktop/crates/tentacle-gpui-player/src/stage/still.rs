//! « Vous regardez encore ? » dans la scène : les gestes qui prouvent une présence
//! (`useStillWatchingActivity` : touche, appui, molette ; le mouvement du pointeur une fois par
//! seconde, en lecture seulement) et l'encart, posé à la place de la pilule de passage. Tant
//! qu'il est là, la pilule et la carte « À suivre » s'effacent (`overlayBesideStillWatching`) ;
//! l'affiche PLEINE de fin reste, l'encart se pose par-dessus.

use gpui::{AnyElement, App, Context, IntoElement, ParentElement, StatefulInteractiveElement, Window};
use tentacle_client::PlayerOverlay;
use tentacle_gpui_kit::t;

use super::PlayerStage;
use crate::chrome::overlay::float_slot;
use crate::chrome::still_watching::{button, card};
use crate::session::still_watching::StillWatchingShown;

/// La hauteur de l'encart.
const CARD: f32 = 190.0;

impl PlayerStage {
    /// Un geste qui prouve une présence (touche, appui, molette).
    pub(super) fn still_activity(&self, cx: &mut Context<Self>) {
        if let Some(playing) = &self.playing {
            playing.still.update(cx, |still, cx| still.activity(cx));
        }
    }

    /// Le pointeur a bougé (compté une fois par seconde, en lecture seulement).
    pub(super) fn still_moved(&self, cx: &mut Context<Self>) {
        if let Some(playing) = &self.playing {
            playing.still.update(cx, |still, cx| still.moved(cx));
        }
    }

    pub(super) fn still_shown(&self, cx: &App) -> Option<StillWatchingShown> {
        self.playing.as_ref()?.still.read(cx).shown()
    }

    /// L'affiche PLEINE de fin est à l'écran : elle reste sous l'encart.
    pub(super) fn final_card_shown(&self, cx: &App) -> bool {
        self.playing.as_ref().is_some_and(|playing| {
            let view = playing.overlay.read(cx).view.as_ref().map(|(view, _)| view.overlay);
            matches!(view, Some(PlayerOverlay::NextCard { is_final: true, .. }))
        })
    }

    /// L'encart, à la place de la pilule ; `lift` : 1 quand les commandes sont là.
    pub(super) fn still_layer(&self, lift: f32, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let shown = self.still_shown(cx)?;
        let buttons = match shown {
            StillWatchingShown::Asking { .. } => {
                // Le décompte coule : la barre et la phrase se redessinent.
                window.request_animation_frame();
                vec![
                    button("continue", t!("player:stillWatching.continue").into(), true).on_click(
                        cx.listener(|stage, _, _, cx| stage.with_still(cx, |still, cx| still.keep_watching(cx))),
                    ),
                    button("pause", t!("player:stillWatching.pause").into(), false)
                        .on_click(cx.listener(|stage, _, _, cx| stage.with_still(cx, |still, cx| still.pause_now(cx)))),
                ]
            }
            StillWatchingShown::Paused => vec![
                button("resume", t!("player:stillWatching.resume").into(), true)
                    .on_click(cx.listener(|stage, _, _, cx| stage.with_still(cx, |still, cx| still.resume(cx)))),
            ],
        };
        Some(
            float_slot(lift, self.room(cx), CARD, self.area().height)
                .child(card(shown, buttons))
                .into_any_element(),
        )
    }

    fn with_still(
        &self,
        cx: &mut Context<Self>,
        act: impl FnOnce(
            &mut crate::session::still_watching::StillWatching,
            &mut Context<crate::session::still_watching::StillWatching>,
        ),
    ) {
        if let Some(playing) = &self.playing {
            playing.still.update(cx, act);
        }
    }
}
