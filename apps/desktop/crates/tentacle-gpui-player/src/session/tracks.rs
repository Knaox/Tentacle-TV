//! LES CHOIX DE PISTES de la séance — audio et sous-titres. Le moteur dit comment un choix
//! s'applique : dans le lecteur quand le fichier se lit tel quel, par un flux renégocié sinon.

use std::rc::Rc;
use std::time::Duration;

use gpui::Context;
use tentacle_client::{AudioSwitch, PlaybackReportsIntent, PlaybackWatchItem, SubtitleSwitch};

use crate::contract::PlayerTrackId;

use super::engine::{report, tracking_props};
use super::native_tracks::{audio_switch, choice_of, image_subtitle, subtitle_switch};
use super::watch::WatchSession;

/// La liste des pistes du lecteur arrive avec le fichier : on l'attend au plus ce temps-là.
const SETTLE_STEP: Duration = Duration::from_millis(100);
const SETTLE_STEPS: u32 = 100;

impl WatchSession {
    /// Lecture directe : les pistes ont été posées PAR LE RANG à l'ouverture. La première image
    /// venue, le moteur les relie par la langue à ce que le lecteur liste — et rien n'est renvoyé
    /// si la piste est déjà la bonne (un `aid` / `sid` reposé vide le cache de mpv).
    pub(super) fn settle_tracks(
        &mut self,
        watch: Rc<PlaybackWatchItem>,
        audio: Option<f64>,
        subtitle: Option<f64>,
        cx: &mut Context<Self>,
    ) {
        let (client, player) = (self.client.clone(), self.player.clone());
        let load_id = player.read(cx).state().load_id;
        cx.spawn(async move |_, cx| {
            for _ in 0..SETTLE_STEPS {
                let (current, started) = player.read_with(cx, |p, _| (p.state().load_id, p.state().started));
                if current != load_id {
                    return;
                }
                if started {
                    break;
                }
                cx.background_executor().timer(SETTLE_STEP).await;
            }
            let state = player.read_with(cx, |p, _| p.state().clone());
            if state.load_id != load_id || !state.started {
                return;
            }
            if let Some(index) = audio
                && let Some(AudioSwitch::Native { id }) = audio_switch(&client, &watch, true, index, &state).await
            {
                let wanted = PlayerTrackId(id);
                if state.current_audio.as_ref() != Some(&wanted) {
                    player.update(cx, |p, _| p.select_audio(wanted));
                }
            }
            if let Some(switch) = subtitle_switch(&client, &watch, true, subtitle, &state).await
                && let Some(choice) = choice_of(&switch)
                && choice != state.current_subtitle
            {
                player.update(cx, |p, _| p.select_subtitle(choice));
            }
        })
        .detach();
    }

    /// Une autre piste audio : le lecteur en change lui-même quand il lit le fichier tel quel ;
    /// sinon le flux se renégocie à la position courante.
    pub fn choose_audio(&mut self, index: f64, cx: &mut Context<Self>) {
        if self.local.is_some() {
            return self.choose_local_audio(index, cx);
        }
        self.audio = Some(index);
        cx.notify();
        let state = self.player.read(cx).state().clone();
        let at = state.position_seconds.unwrap_or(0.0);
        let (Some(stream), Some(Ok(watch))) = (self.stream.clone(), self.watch.clone()) else {
            return self.reopen(at, cx);
        };
        let (client, player) = (self.client.clone(), self.player.clone());
        cx.spawn(async move |this, cx| {
            match audio_switch(&client, &watch, stream.is_direct_play, index, &state).await {
                Some(AudioSwitch::Native { id }) => {
                    player.update(cx, |p, _| p.select_audio(PlayerTrackId(id)));
                    // Jellyfin apprend la piste jouée (son tableau de bord la montre).
                    let playback = Box::new(tracking_props(&stream, &watch.item_id, Some(index)));
                    report(&client, PlaybackReportsIntent::ReportPlayback { playback }).await;
                }
                _ => {
                    let _ = this.update(cx, |session, cx| session.reopen(at, cx));
                }
            }
        })
        .detach();
    }

    /// Un autre sous-titre (ou aucun) : la piste du fichier, sinon le fichier à part au format
    /// natif ; une IMAGE sur un flux transcodé s'incruste — le flux se renégocie, comme pour la
    /// retirer.
    pub fn show_subtitle(&mut self, index: Option<f64>, cx: &mut Context<Self>) {
        if self.local.is_some() {
            return self.show_local_subtitle(index, cx);
        }
        let previous = std::mem::replace(&mut self.subtitle, index);
        cx.notify();
        let (Some(stream), Some(Ok(watch))) = (self.stream.clone(), self.watch.clone()) else {
            return;
        };
        let direct = stream.is_direct_play;
        let burned = !direct && image_subtitle(&watch, previous).is_some();
        let (client, player) = (self.client.clone(), self.player.clone());
        let state = player.read(cx).state().clone();
        cx.spawn(async move |this, cx| {
            let at = state.position_seconds.unwrap_or(0.0);
            match subtitle_switch(&client, &watch, direct, index, &state).await {
                Some(SubtitleSwitch::BurnIn { .. }) => {
                    let _ = this.update(cx, |session, cx| session.reopen(at, cx));
                }
                Some(_) if burned => {
                    let _ = this.update(cx, |session, cx| session.reopen(at, cx));
                }
                Some(switch) => {
                    if let Some(choice) = choice_of(&switch) {
                        player.update(cx, |p, _| p.select_subtitle(choice));
                    }
                }
                None => {}
            }
        })
        .detach();
    }
}
