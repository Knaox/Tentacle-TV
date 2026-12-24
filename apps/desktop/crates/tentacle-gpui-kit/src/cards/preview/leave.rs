//! L'aperçu RENDU quoi qu'il arrive (D-4, D-12) — la référence démonte la session d'aperçu avec
//! sa carte : une navigation (fiche, lecture, autre page), une carte qui disparaît, une carte qui
//! n'est plus dessinée (recouverte, fenêtre cachée) ne laissent jamais une bande-annonce jouer
//! derrière. Trois gardes, posées à la naissance du pilote :
//!
//! - la carte relâchée (`on_release`) rend son ticket, même sans un dernier rendu ;
//! - une navigation (`route::observe`) rend l'aperçu tout de suite, sans fondu de sortie ;
//! - le lecteur dit qu'il n'est plus peint (`VideoEvent::Unseen`, la porte le voit) : la carte
//!   n'est plus survolée — GPUI ne dit pas « sortie » à un élément qu'il ne dessine plus ;
//! - Tentacle n'est plus devant : tout s'arrête, à toute étape (`crate::front`, par les portes) ;
//! - Échap, un appui ailleurs (en douceur), la fenêtre redimensionnée (net) ; elle ne se rouvre qu'à un NOUVEAU survol.
use gpui::{App, Context, Subscription, Window};

use super::drive::Msg;
use super::port;
use crate::cards::{TitleCard, Tween};
use crate::route;

/// Les gardes d'un pilote : la navigation (gardée), la carte relâchée (posée une fois).
pub(super) fn guards(cx: &mut Context<TitleCard>) -> Subscription {
    let id = cx.entity_id();
    cx.on_release(move |card: &mut TitleCard, cx: &mut App| {
        card.give_back_video(cx);
        // Disparue sous le pointeur, elle ne retient plus l'attention de personne.
        super::gates::gates(cx).update(cx, |gates, _| gates.set_wanting(id, false));
    })
    .detach();
    route::observe(cx, |card, cx| card.drop_preview(cx))
}

impl TitleCard {
    /// Rend le ticket de la vidéo au lecteur (la vidéo s'arrête, plus rien n'est peint). Le cycle
    /// en cours est tenu pour « monté » : sa sortie (encore montée le temps du fondu) ne la
    /// redemande pas.
    fn give_back_video(&mut self, cx: &mut App) {
        if let Some(drive) = self.preview.as_mut() {
            super::video::give_back(drive, cx);
        }
    }

    /// Tentacle passe derrière une autre app : la vidéo est rendue tout de suite. La carte n'est pas refusée pour
    /// autant (`dismissed`) : revenu devant, un vrai mouvement la rouvre.
    pub(crate) fn silence(&mut self, cx: &mut Context<Self>) {
        if self.preview.as_ref().is_some_and(|drive| drive.loaded.is_some()) {
            super::trace::line(&self.model.key, || "plus devant : aperçu coupé".to_owned());
            self.give_back_video(cx);
        }
    }

    /// On s'en va (une navigation) : la vidéo est rendue, la mini-carte disparaît sans fondu, la
    /// carte n'est plus survolée — la machine repart au repos.
    pub(crate) fn drop_preview(&mut self, cx: &mut Context<Self>) {
        let busy = self.preview.as_ref().is_some_and(|drive| drive.ticket.is_some())
            || self.hovered
            || self.is_open()
            || self.mini.target() > 0.0;
        if !busy {
            return;
        }
        super::trace::line(&self.model.key, || "navigation : aperçu rendu".to_owned());
        self.give_back_video(cx);
        self.mini = Tween::at(0.0);
        self.open.snap(0.0);
        self.forget_trailer();
        self.card_hover = false;
        self.mini_hover = false;
        self.set_hovered(false, cx);
        cx.notify();
    }

    /// Le lecteur ne voit plus sa vidéo peinte : la carte n'est plus à l'écran.
    pub(crate) fn lost_sight(&mut self, cx: &mut Context<Self>) {
        super::trace::line(&self.model.key, || "vidéo plus peinte : aperçu rendu".to_owned());
        if let Some(drive) = self.preview.as_mut() {
            // Le ticket est déjà rendu par la porte ; ce cycle ne la redemande pas.
            drive.ticket = None;
            drive.loaded = Some(drive.state.cycle);
            drive.video_since = None;
            drive.send(Msg::Video(port::VideoEvent::Preempted));
        }
        self.card_hover = false;
        self.mini_hover = false;
        self.set_hovered(false, cx);
    }

    /// Ferme la mini-carte (`close(cause)`) : en douceur ou net ; la carte reste survolée mais
    /// n'ouvre plus d'aperçu avant d'avoir été quittée (`gateAfterClose`).
    pub(crate) fn dismiss_preview(&mut self, soft: bool, cx: &mut Context<Self>) {
        let open = self
            .preview
            .as_ref()
            .is_some_and(|drive| drive.visible() || drive.ticket.is_some())
            || self.is_open();
        if !open {
            return;
        }
        super::trace::line(&self.model.key, || format!("mini-carte fermée (douce : {soft})"));
        self.dismissed = true;
        self.give_back_video(cx);
        if !soft {
            self.mini = Tween::at(0.0);
        }
        // Refusée ou fenêtre quittée : rien ne se rouvre sous un pointeur immobile, ni ici ni chez
        // la voisine (`previewQuietsAfter`) ; le moteur n'a plus de survol (`engage.rs`).
        super::gates::gates(cx).update(cx, |gates, cx| gates.quiet(cx));
        self.sync_engine(cx);
        cx.notify();
    }

    /// Les gardes de la fenêtre, posées une fois : Échap → en douceur ; redimensionnée → net. (Un écouteur posé à la peinture n'entend que le chemin du focus, un observateur de
    /// frappes rien de ce qu'une autre surface a pris : Échap passe par l'INTERCEPTION, avant
    /// toute distribution, sans arrêter la touche — le `keydown` de la page.)
    pub(crate) fn watch_window(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.preview.as_ref().is_none_or(|drive| drive.window_guards.is_some()) {
            return;
        }
        let mut size = window.viewport_size();
        let card = cx.entity().downgrade();
        let escape = App::intercept_keystrokes(cx, move |event, _, cx| {
            if event.keystroke.key == "escape" {
                crate::comeback::escape_spent();
                let _ = card.update(cx, |card, cx| card.dismiss_preview(true, cx));
            }
        });
        let guards = [
            escape,
            cx.observe_window_bounds(window, move |card, window, cx| {
                let now = window.viewport_size();
                if now != size {
                    size = now;
                    card.dismiss_preview(false, cx);
                }
            }),
        ];
        if let Some(drive) = self.preview.as_mut() {
            drive.window_guards = Some(guards);
        }
    }
}
