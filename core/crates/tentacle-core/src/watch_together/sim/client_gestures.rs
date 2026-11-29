//! Ce qui vient du LECTEUR et de l'utilisateur d'un client du banc : les
//! évènements du lecteur rapportés au moteur, les gestes, les accidents.

use super::client::{Client, Ctx};
use super::player::PlayerEvent;
use super::world::Gesture;

impl Client {
    pub(super) fn player_event(&mut self, event: PlayerEvent, ctx: &mut Ctx<'_>) {
        match event {
            PlayerEvent::Buffering(buffering) => {
                self.step(ctx, |engine, step| engine.notify_buffering(buffering, None, step))
            }
            // Lancé tout seul au chargement, puis remis en pause par le moteur : il ne joue pas.
            PlayerEvent::PlayState(false) if self.player.paused => {}
            PlayerEvent::PlayState(paused) => {
                self.step(ctx, |engine, step| engine.notify_play_state(paused, false, step))
            }
            PlayerEvent::Seeked { seconds, explicit } => {
                self.step(ctx, |engine, step| engine.notify_seek(seconds, explicit, step))
            }
        }
    }

    /// Un geste de l'utilisateur, ou un accident du lecteur.
    pub fn gesture(&mut self, gesture: &Gesture, ctx: &mut Ctx<'_>) {
        match *gesture {
            Gesture::Pause => self.player.user_pause(),
            Gesture::Play => {
                // La salle prend la lecture demandée ; sinon le lecteur joue.
                if !self.step(ctx, |engine, step| engine.request_play(step)) {
                    self.player.user_play();
                }
            }
            Gesture::Seek(seconds) => self.player.user_seek(seconds),
            Gesture::Stall(ms) => {
                let event = self.player.stall(ms);
                self.report(event, ctx);
            }
            Gesture::Glitch(delta) => self.player.glitch(delta),
        }
    }
}
