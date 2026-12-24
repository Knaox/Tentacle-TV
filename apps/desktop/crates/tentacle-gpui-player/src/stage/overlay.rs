//! La coquille de lecture dans la scène : ce que le moteur dit de montrer (pilule d'un passage,
//! carte de la suite), les gestes de l'utilisateur rendus au moteur, et ses effets joués (un
//! saut, l'épisode suivant, la fin de la lecture).

use std::time::Instant;

use gpui::{
    AnimationExt, Context, InteractiveElement, IntoElement, ParentElement, SharedString, StatefulInteractiveElement,
    Styled, Window, div,
};
use tentacle_client::{PlaybackOverlayEffect, PlaybackOverlayGesture, PlayerOverlay, SkipLabelKey};
use tentacle_gpui_kit::i18n::tr_with;
use tentacle_gpui_kit::{Icon, route, t, theme};

use super::PlayerStage;
use crate::chrome::buttons::{Tone, glyph, round};
use crate::chrome::final_card::{FinalCard, final_card};
use tentacle_gpui_kit::playback::{UpNextCard, up_next_card};

use crate::chrome::overlay::{countdown_elapsed, float_slot, pill};
use crate::chrome::tip::tip;
use crate::chrome::tokens::{HEAD_INLINE, head_top};
use crate::contract::SeekMode;

/// La clé i18n d'un libellé de saut (`skipIntro`), et sa forme à décompte (`skipIntroIn`).
fn skip_label(key: SkipLabelKey, countdown: Option<f64>) -> String {
    let name = serde_json::to_value(key)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_default();
    match countdown {
        Some(seconds) => tr_with(
            &format!("player:{name}In"),
            &[("seconds", format!("{}", seconds.ceil()))],
        ),
        None => tr_with(&format!("player:{name}"), &[]),
    }
}

impl PlayerStage {
    /// Un effet demandé par le moteur.
    pub(super) fn on_overlay_effect(&mut self, effect: &PlaybackOverlayEffect, cx: &mut Context<Self>) {
        let Some(playing) = &self.playing else { return };
        match effect {
            PlaybackOverlayEffect::Seek { to_ms } => {
                let target = to_ms / 1000.0;
                playing
                    .player
                    .update(cx, |player, _| player.seek(target, SeekMode::Exact));
            }
            // Réduite en incrustation, l'épisode suivant s'enchaîne DANS la fenêtre PiP, sans tirer
            // l'utilisateur hors de la page qu'il parcourt (`PlayerStage` de la référence) ; la fin
            // de la lecture, elle, la ferme.
            PlaybackOverlayEffect::NextEpisode if self.in_pip() => self.chain_in_pip(cx),
            PlaybackOverlayEffect::EndOfPlayback if self.in_pip() => self.close_because("end-in-pip", cx),
            PlaybackOverlayEffect::NextEpisode => self.go_episode(true, cx),
            // La fin de la lecture : la fiche du titre prend la place du lecteur.
            PlaybackOverlayEffect::EndOfPlayback => {
                let item_id = playing.target.item_id.clone();
                route::replace(format!("/media/{item_id}"), cx);
            }
            _ => {}
        }
    }

    fn overlay_gesture(&mut self, gesture: PlaybackOverlayGesture, cx: &mut Context<Self>) {
        // Un refus (la suite, un passage) se dit aussi au groupe de Watch Together.
        let shown = self
            .playing
            .as_ref()
            .and_then(|playing| playing.overlay.read(cx).view.clone());
        if let (PlaybackOverlayGesture::Dismiss, Some((view, _))) = (gesture, shown) {
            self.wt_dismissed(&view.overlay, cx);
        }
        if let Some(playing) = &self.playing {
            playing
                .overlay
                .update(cx, |overlay, cx| overlay.step(Some(gesture), cx));
        }
    }

    /// Ce que la coquille montre ; `lift` : 1 quand les commandes sont là (elle se pose au-dessus).
    /// Rend aussi s'il faut redemander une image (un décompte court).
    pub(super) fn overlay_layer(
        &self,
        lift: f32,
        now: Instant,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<(gpui::AnyElement, bool)> {
        let playing = self.playing.as_ref()?;
        let (view, seen) = playing.overlay.read(cx).view.clone()?;
        let (room, area) = (self.room(cx), self.area().height);
        // Entre deux pas du moteur le décompte continue de couler.
        let drift = now.saturating_duration_since(seen).as_secs_f64();
        let running = |seconds: Option<f64>| seconds.map(|seconds| (seconds - drift).max(0.0));
        // La note de l'épisode vu, sur l'affiche PLEINE de fin seulement (avant les gestes : elle emprunte `cx`).
        let mut rating = matches!(view.overlay, PlayerOverlay::NextCard { is_final: true, .. })
            .then(|| self.end_rating_row(cx))
            .flatten();
        let cross = matches!(view.overlay, PlayerOverlay::NextCard { is_final: true, .. }).then(|| {
            let close = glyph(Icon::XBold, Tone::Plain);
            let words = Some(t!("player:backToDetails").into());
            round(window, cx, "player-final-cross", close, words, Tone::Plain)
                .absolute()
                .right(HEAD_INLINE)
                .top(head_top(window))
        });
        let skip = cx.listener(|stage, _, _, cx| stage.overlay_gesture(PlaybackOverlayGesture::SkipNow, cx));
        let play = cx.listener(|stage, _, _, cx| stage.overlay_gesture(PlaybackOverlayGesture::PlayNow, cx));
        let dismiss = || cx.listener(|stage, _, _, cx| stage.overlay_gesture(PlaybackOverlayGesture::Dismiss, cx));
        match view.overlay {
            PlayerOverlay::None => None,
            PlayerOverlay::Skip {
                label_key,
                countdown_seconds,
                dismissible,
                ..
            } => {
                let left = running(countdown_seconds);
                let elapsed = left.and_then(|left| countdown_elapsed(left, view.countdown_totals.skip_ms));
                let close = dismissible.then(|| div().id("player-skip-dismiss").on_click(dismiss()));
                let action = div().id("player-skip").on_click(skip);
                let element = float_slot(lift, room, PILL, area).child(rising(
                    "player-pill-in",
                    pill(skip_label(label_key, left), elapsed, action, close),
                    PILL_IN,
                ));
                Some((element.into_any_element(), left.is_some()))
            }
            PlayerOverlay::NextButton { dismissible } => {
                let close = dismissible.then(|| div().id("player-skip-dismiss").on_click(dismiss()));
                let action = div().id("player-skip").on_click(play);
                let element = float_slot(lift, room, PILL, area).child(rising(
                    "player-next-pill-in",
                    pill(t!("player:goToNextEpisode"), None, action, close),
                    PILL_IN,
                ));
                Some((element.into_any_element(), false))
            }
            PlayerOverlay::NextCard {
                countdown_seconds,
                is_final,
                ..
            } => {
                let next = playing
                    .session
                    .read(cx)
                    .watch
                    .as_ref()
                    .and_then(|watch| watch.as_ref().ok())
                    .and_then(|watch| watch.next_episode.clone())?;
                let left = running(countdown_seconds);
                let play_label: SharedString = match left {
                    Some(seconds) => t!("player:playNowIn", seconds = seconds.ceil()).into(),
                    None => t!("player:playNow").into(),
                };
                let elapsed = left.and_then(|left| countdown_elapsed(left, view.countdown_totals.next_ms));
                if let Some(cross) = cross.filter(|_| is_final) {
                    // L'affiche PLEINE de fin (`NextEpisodeFullscreen`) : tout le lecteur.
                    let (label, title) = FinalCard::split_title(&next.title);
                    let card = FinalCard {
                        label,
                        title,
                        description: next.description.map(SharedString::from),
                        image: next.image_url,
                        play_label,
                        elapsed,
                        rating: rating.take(),
                    };
                    let element = final_card(
                        card,
                        div().id("player-final-play").on_click(play),
                        cross.on_click(dismiss()),
                        div().id("player-final-back").on_click(dismiss()),
                        window,
                    );
                    return Some((element.into_any_element(), left.is_some()));
                }
                let card = UpNextCard {
                    title: SharedString::from(next.title),
                    image: next.image_url,
                    play_label,
                    elapsed,
                };
                let card = up_next_card(
                    card,
                    div().id("player-upnext-play").on_click(play),
                    div()
                        .id("player-upnext-dismiss")
                        .tooltip(tip(t!("player:dismiss")))
                        .on_click(dismiss()),
                );
                let element =
                    float_slot(lift, room, UP_NEXT, area).child(rising("player-upnext-in", card, theme::DURATION_BASE));
                Some((element.into_any_element(), left.is_some()))
            }
        }
    }
}

/// Les hauteurs de ce qui flotte : la pilule, la carte « À suivre ».
const PILL: f32 = 44.0;
const UP_NEXT: f32 = 302.0;

/// La pilule entre en montant de 8 points, en fondu, 200 ms ; la carte « À suivre » de même. Une surface
/// qui reparaît rejoue son entrée (l'état de l'animation ne survit pas à une image sans elle).
const PILL_IN: std::time::Duration = std::time::Duration::from_millis(200);

fn rising(id: &'static str, element: gpui::Div, duration: std::time::Duration) -> impl IntoElement {
    element.relative().with_animation(
        id,
        gpui::Animation::new(duration).with_easing(theme::ease_out_css()),
        |element, t| element.opacity(t).top(gpui::px(8.0 * (1.0 - t))),
    )
}
