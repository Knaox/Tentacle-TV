//! Les GESTES du lecteur : ce que font les boutons, les touches et le pointeur. Chacun passe par
//! le lecteur (`video::Player`) ou la séance du moteur — aucune règle de lecture ici.

use std::time::{Duration, Instant};

use gpui::{Context, Window};
use tentacle_client::PlayerGesture;
use tentacle_gpui_kit::bar::{self, BarAction};

use super::PlayerStage;
use crate::chrome::Panel;
use crate::chrome::flash::{SKIP_BADGE, accumulate};
use crate::chrome::tokens::HIDE_AFTER;
use crate::contract::SeekMode;

/// Un panneau ouvert laisse tant de fois plus de temps avant que tout s'efface.
const READING: u32 = 3;

impl PlayerStage {
    /// Un geste : les commandes paraissent, et s'effaceront 3 s après le DERNIER geste, en lecture
    /// (`useControlsAutoHide`). Un seul minuteur court à la fois.
    pub(crate) fn wake(&mut self, cx: &mut Context<Self>) {
        let now = Instant::now();
        self.last_activity = now;
        self.cursor_hide_pending = false;
        if self.chrome.presence.set(true, now) {
            self.tell_overlay(true, cx);
            cx.notify();
        }
        if self.hide_armed || self.playing.is_none() {
            return;
        }
        self.hide_armed = true;
        let epoch = self.chrome.wake_epoch;
        cx.spawn(async move |this, cx| {
            loop {
                let Ok(Some(wait)) = this.update(cx, |stage, cx| stage.hide_due(epoch, cx)) else {
                    return;
                };
                cx.background_executor().timer(wait).await;
            }
        })
        .detach();
    }

    /// Le temps qu'il reste avant de masquer ; `None` : c'est fait (ou la lecture est en pause, ou
    /// une autre lecture a pris la scène).
    fn hide_due(&mut self, epoch: u64, cx: &mut Context<Self>) -> Option<Duration> {
        if epoch != self.chrome.wake_epoch {
            return None;
        }
        // Un geste dans le chat de Watch Together compte comme un geste sur l'image, et sa saisie
        // focalisée ou son sélecteur ouvert retiennent les commandes (`playback::controls_hide_wait`).
        // Un panneau ouvert se lit — un résumé, une liste de pistes — sans bouger la souris.
        let after = hide_after() * if self.chrome.panel.is_some() { READING } else { 1 };
        if let Some(wait) = tentacle_gpui_kit::playback::controls_hide_wait(self.last_activity, after) {
            return Some(wait);
        }
        let now = Instant::now();
        self.hide_armed = false;
        let playing = self
            .playing
            .as_ref()
            .is_some_and(|playing| !playing.player.read(cx).state().paused);
        if playing && self.chrome.presence.set(false, now) {
            self.chrome.hover = None;
            self.cursor_hide_pending = true;
            self.tell_overlay(false, cx);
            cx.notify();
        }
        None
    }

    /// Les commandes paraissent ou se retirent : la coquille de lecture le dit au moteur, et le kit à
    /// qui les suit (le chat de Watch Together).
    fn tell_overlay(&mut self, visible: bool, cx: &mut Context<Self>) {
        tentacle_gpui_kit::playback::set_player_controls_visible(cx, visible);
        if let Some(playing) = &self.playing {
            playing
                .overlay
                .update(cx, |overlay, cx| overlay.set_controls_visible(visible, cx));
        }
    }

    pub(crate) fn toggle_pause(&mut self, cx: &mut Context<Self>) {
        let Some(playing) = &self.playing else { return };
        let paused = playing.player.read(cx).state().paused;
        // Watch Together, sur le titre du groupe : la reprise se demande au moteur (une reprise commune).
        if paused && playing.session.read(cx).state.in_room {
            return playing.session.read(cx).gesture(PlayerGesture::Play, cx);
        }
        playing
            .player
            .update(cx, |player, _| if paused { player.play() } else { player.pause() });
    }

    /// Reculer ou avancer de `delta` secondes, dans les bornes du titre.
    pub(crate) fn skip_by(&mut self, delta: f64, cx: &mut Context<Self>) {
        let Some(playing) = &self.playing else { return };
        let player = playing.player.read(cx);
        let state = player.state();
        let Some(target) = skip_target(
            player.seek_target(),
            playing.session.read(cx).film_position(state),
            delta,
            state.duration_seconds,
        ) else {
            return;
        };
        playing
            .player
            .update(cx, |player, _| player.seek(target, SeekMode::Exact));
        // La pilule de saut : cumulée tant que les sauts vont dans le même sens (`useSkipFlash`).
        let now = Instant::now();
        let shown = self
            .chrome
            .skip
            .filter(|(_, at)| now.saturating_duration_since(*at) < SKIP_BADGE)
            .map(|(total, _)| total);
        self.chrome.skip = Some((accumulate(shown, delta), now));
        cx.notify();
    }

    /// La sourdine, gardée sur l'appareil pour les lectures suivantes (`sound.rs`).
    pub(crate) fn toggle_mute(&mut self, cx: &mut Context<Self>) {
        let Some(playing) = &self.playing else { return };
        let muted = playing.player.read(cx).state().muted;
        playing.player.update(cx, |player, _| player.set_muted(!muted));
        super::sound::save_muted(!muted, cx);
    }

    /// Le volume, de 0 à 1 ; le monter rétablit le son. Gardé, lui aussi, pour la suite.
    pub(crate) fn set_volume(&mut self, volume: f64, cx: &mut Context<Self>) {
        let Some(playing) = &self.playing else { return };
        let muted = playing.player.read(cx).state().muted;
        playing.player.update(cx, |player, _| {
            player.set_volume(volume);
            if muted && volume > 0.0 {
                player.set_muted(false);
            }
        });
        super::sound::save_volume(volume, cx);
        if muted && volume > 0.0 {
            super::sound::save_muted(false, cx);
        }
    }

    pub(crate) fn toggle_fullscreen(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        window.toggle_fullscreen();
        cx.notify();
    }

    /// L'épisode voisin, s'il existe : la lecture le remplace (touches N et P, boutons).
    pub(crate) fn go_episode(&mut self, next: bool, cx: &mut Context<Self>) {
        let Some(playing) = &self.playing else { return };
        let Some(Ok(watch)) = playing.session.read(cx).watch.clone() else {
            return;
        };
        let episode = if next {
            &watch.next_episode
        } else {
            &watch.previous_episode
        };
        if let Some(item_id) = episode.as_ref().map(|episode| episode.item_id.clone()) {
            self.chain_to(item_id, cx);
        }
    }

    /// Ouvre ou ferme un panneau ; un seul à la fois, la discussion du groupe comprise.
    pub(crate) fn toggle_panel(&mut self, panel: Panel, window: &mut Window, cx: &mut Context<Self>) {
        self.chrome.panel = if self.chrome.panel == Some(panel) {
            None
        } else {
            close_chat(window, cx);
            Some(panel)
        };
        cx.notify();
    }

    /// Le glisser de la barre commence : la lecture se met en pause le temps du geste.
    pub(crate) fn begin_scrub(&mut self, fraction: f32, cx: &mut Context<Self>) {
        let Some(playing) = &self.playing else { return };
        let state = playing.player.read(cx).state();
        let Some(duration) = state.duration_seconds.filter(|duration| *duration > 0.0) else {
            return;
        };
        let was_playing = !state.paused;
        if was_playing {
            // La pause du glisser et la reprise à la levée ne sont pas des gestes : pas de témoin.
            let now = Instant::now();
            self.chrome.flash_rule.arm(now);
            self.chrome.flash_rule.arm(now);
        }
        self.chrome.scrub = Some((fraction, was_playing));
        playing.player.update(cx, |player, _| {
            if was_playing {
                player.pause();
            }
            player.seek(f64::from(fraction) * duration, SeekMode::Fast);
        });
        cx.notify();
    }

    pub(crate) fn scrub_to(&mut self, fraction: f32, cx: &mut Context<Self>) {
        let (Some(playing), Some((_, was_playing))) = (&self.playing, self.chrome.scrub) else {
            return;
        };
        let duration = playing.player.read(cx).state().duration_seconds.unwrap_or(0.0);
        self.chrome.scrub = Some((fraction, was_playing));
        playing.player.update(cx, |player, _| {
            player.seek(f64::from(fraction) * duration, SeekMode::Fast)
        });
        cx.notify();
    }

    /// Le doigt est levé : le saut exact, et la lecture reprend si elle jouait.
    pub(crate) fn end_scrub(&mut self, cx: &mut Context<Self>) {
        let (Some(playing), Some((fraction, was_playing))) = (&self.playing, self.chrome.scrub.take()) else {
            return;
        };
        let duration = playing.player.read(cx).state().duration_seconds.unwrap_or(0.0);
        playing.player.update(cx, |player, _| {
            player.seek(f64::from(fraction) * duration, SeekMode::Exact);
            if was_playing {
                player.play();
            }
        });
        cx.notify();
    }
}

/// Le délai avant que les commandes s'effacent. Banc : `TENTACLE_BENCH_HIDE_MS` le raccourcit (cent
/// allers-retours se mesurent en deux minutes).
fn hide_after() -> Duration {
    let bench = crate::hooks::bench_var("TENTACLE_BENCH_HIDE_MS");
    let bench = bench.and_then(|value| value.to_str().and_then(|text| text.parse().ok()));
    bench.map_or(HIDE_AFTER, Duration::from_millis)
}

/// Ferme la discussion du groupe si elle est ouverte ; rend vrai si elle l'était.
pub(super) fn close_chat(window: &mut Window, cx: &mut gpui::App) -> bool {
    bar::is_open(BarAction::GroupChat, cx) && bar::run(BarAction::GroupChat, None, window, cx)
}

/// La cible d'un saut relatif. Un saut encore EN VOL sert de départ (la position publiée date d'avant
/// lui) : deux flèches enchaînées font +60 s, jamais deux fois la même place (relevé de banc : deux
/// appuis à 170 ms → deux sauts à 33,000 s).
pub(crate) fn skip_target(
    in_flight: Option<f64>,
    position: Option<f64>,
    delta: f64,
    duration: Option<f64>,
) -> Option<f64> {
    let mut target = (in_flight.or(position)? + delta).max(0.0);
    if let Some(duration) = duration.filter(|duration| *duration > 0.0) {
        target = target.min(duration);
    }
    Some(target)
}

#[cfg(test)]
mod tests {
    use super::skip_target;

    #[test]
    fn stacked_skips_add_up_from_the_seek_in_flight() {
        // Premier appui à 100 s : +30 → 130 ; le second part de 130, pas de la position périmée.
        assert_eq!(skip_target(None, Some(100.0), 30.0, Some(3_600.0)), Some(130.0));
        assert_eq!(skip_target(Some(130.0), Some(100.0), 30.0, Some(3_600.0)), Some(160.0));
        assert_eq!(skip_target(Some(130.0), Some(100.0), -10.0, Some(3_600.0)), Some(120.0));
    }

    #[test]
    fn a_skip_stays_within_the_title() {
        assert_eq!(skip_target(None, Some(5.0), -10.0, Some(60.0)), Some(0.0));
        assert_eq!(skip_target(None, Some(50.0), 30.0, Some(60.0)), Some(60.0));
        assert_eq!(skip_target(None, None, 30.0, Some(60.0)), None, "sans position : rien");
    }
}
