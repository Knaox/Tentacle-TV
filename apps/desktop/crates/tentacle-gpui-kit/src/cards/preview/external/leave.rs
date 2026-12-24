//! L'aperçu d'une case RENDU quoi qu'il arrive — les gardes de la carte de bibliothèque
//! (`preview/leave.rs`) : la session relâchée (la case n'est plus dessinée) rend son ticket ; une
//! navigation le rend tout de suite, sans fondu ; le lecteur qui ne voit plus sa vidéo peinte
//! la rend ; Échap, un appui ailleurs, la fenêtre quittée (en douceur), la fenêtre redimensionnée
//! (net) ferment la mini-carte, qui ne se rouvre qu'à un NOUVEAU survol.
use gpui::{App, Context, Subscription, Window};

use super::super::drive::Msg;
use super::super::{gates, port, video};
use super::session::PreviewSession;
use crate::cards::Tween;
use crate::route;

/// Les gardes d'un pilote : la navigation (gardée), la session relâchée (posée une fois).
pub(super) fn guards(cx: &mut Context<PreviewSession>) -> Subscription {
    let id = cx.entity_id();
    cx.on_release(move |session: &mut PreviewSession, cx: &mut App| {
        session.give_back_video(cx);
        gates::gates(cx).update(cx, |gates, _| gates.set_wanting(id, false));
    })
    .detach();
    route::observe(cx, |session, cx| session.drop_preview(cx))
}

impl PreviewSession {
    pub(super) fn give_back_video(&mut self, cx: &mut App) {
        if let Some(drive) = self.preview.as_mut() {
            video::give_back(drive, cx);
        }
    }

    /// Tentacle passe derrière une autre app : la vidéo est rendue tout de suite.
    pub(super) fn silence(&mut self, cx: &mut Context<Self>) {
        if self.preview.as_ref().is_some_and(|drive| drive.loaded.is_some()) {
            self.give_back_video(cx);
        }
    }

    /// On s'en va (une navigation) : la vidéo est rendue, la mini-carte disparaît sans fondu, la
    /// case n'est plus survolée — la machine repart au repos.
    fn drop_preview(&mut self, cx: &mut Context<Self>) {
        let busy = self.preview.as_ref().is_some_and(|drive| drive.ticket.is_some())
            || self.hovered
            || self.mini.target() > 0.0;
        if !busy {
            return;
        }
        super::super::trace::line(&self.key, || "navigation : aperçu rendu".to_owned());
        self.give_back_video(cx);
        self.mini = Tween::at(0.0);
        self.card_hover = false;
        self.mini_hover = false;
        self.hovered = false;
        self.pointer = None;
        self.sync_engine(cx);
        cx.notify();
    }

    /// Le lecteur ne voit plus sa vidéo peinte : la case n'est plus à l'écran.
    pub(super) fn lost_sight(&mut self, cx: &mut Context<Self>) {
        super::super::trace::line(&self.key, || "vidéo plus peinte : aperçu rendu".to_owned());
        if let Some(drive) = self.preview.as_mut() {
            // Le ticket est déjà rendu par la porte ; ce cycle ne la redemande pas.
            drive.ticket = None;
            drive.loaded = Some(drive.state.cycle);
            drive.video_since = None;
            drive.send(Msg::Video(port::VideoEvent::Preempted));
        }
        self.card_hover = false;
        self.mini_hover = false;
        self.hovered = false;
        self.sync_engine(cx);
    }

    /// Ferme la mini-carte : en douceur ou net ; la case reste survolée mais n'ouvre plus d'aperçu
    /// avant d'avoir été quittée (`gateAfterClose`).
    pub(super) fn dismiss_preview(&mut self, soft: bool, cx: &mut Context<Self>) {
        let open = self
            .preview
            .as_ref()
            .is_some_and(|drive| drive.visible() || drive.ticket.is_some());
        if !open {
            return;
        }
        super::super::trace::line(&self.key, || format!("mini-carte fermée (douce : {soft})"));
        self.dismissed = true;
        self.give_back_video(cx);
        if !soft {
            self.mini = Tween::at(0.0);
        }
        // Rien ne se rouvre sous un pointeur immobile, ni ici ni chez la voisine.
        gates::gates(cx).update(cx, |gates, cx| gates.quiet(cx));
        self.sync_engine(cx);
        cx.notify();
    }

    /// Les gardes de la fenêtre, posées une fois (à la première mini-carte montrée) : quittée ou
    /// Échap → en douceur ; redimensionnée → net. Échap passe par l'INTERCEPTION, sans arrêter
    /// la touche (le `keydown` de la page).
    pub(super) fn watch_window(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.preview.as_ref().is_none_or(|drive| drive.window_guards.is_some()) {
            return;
        }
        let mut size = window.viewport_size();
        let session = cx.entity().downgrade();
        let escape = App::intercept_keystrokes(cx, move |event, _, cx| {
            if event.keystroke.key == "escape" {
                crate::comeback::escape_spent();
                let _ = session.update(cx, |session, cx| session.dismiss_preview(true, cx));
            }
        });
        let guards = [
            escape,
            cx.observe_window_bounds(window, move |session, window, cx| {
                let now = window.viewport_size();
                if now != size {
                    size = now;
                    session.dismiss_preview(false, cx);
                }
            }),
        ];
        if let Some(drive) = self.preview.as_mut() {
            drive.window_guards = Some(guards);
        }
    }
}
