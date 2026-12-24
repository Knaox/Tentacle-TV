//! LA VIDÉO SEULE : la souris immobile un moment sur une bande-annonce, le titre, les gestes et le son s'effacent en
//! douceur ; au premier mouvement ils sont de retour, à la même place. Jamais sous une souris posée sur un bouton.
use std::time::Duration;

use gpui::{Context, Window};

use crate::cards::TitleCard;
use crate::cards::open::flap::Film;
use crate::theme;

/// Immobile depuis tant.
const STILL: Duration = Duration::from_secs(2);
const FADE: Duration = Duration::from_millis(420);
/// Le retour se voit à peine : on a bougé pour viser.
const BACK: Duration = Duration::from_millis(110);

impl TitleCard {
    /// Où en est sa bande-annonce, à cette image.
    pub(crate) fn film(&self, window: &mut Window, cx: &gpui::App) -> Film {
        if self.awake.is_running() {
            window.request_animation_frame();
        }
        let playing = self.playing(cx);
        // L'image revient : le volet entier avec elle.
        let awake = self.awake.value(theme::ease_out());
        Film {
            playing,
            awake: 1.0 - (1.0 - awake) * playing,
        }
    }

    /// Au dessin : une bande-annonce qui commence compte ses deux secondes ; finie, tout est rendu.
    pub(crate) fn watch_rest(&mut self, cx: &mut Context<Self>) {
        let playing = self.playing(cx) > 0.5;
        if playing && self.rest_watch.is_none() {
            self.count_rest(cx);
        } else if !playing && self.rest_watch.is_some() {
            self.rest_watch = None;
            self.awake.snap(1.0);
        }
    }

    /// La souris a bougé sur la carte.
    pub(crate) fn stir(&mut self, cx: &mut Context<Self>) {
        if self.rest_watch.is_none() {
            return;
        }
        if self.awake.target() < 1.0 {
            self.awake.go(1.0, BACK, theme::ease_out());
            cx.notify();
        }
        self.count_rest(cx);
    }

    fn count_rest(&mut self, cx: &mut Context<Self>) {
        self.rest_watch = Some(cx.spawn(async move |card, cx| {
            cx.background_executor().timer(STILL).await;
            let _ = card.update(cx, |card, cx| {
                let busy = card.on_control || card.sound_hover || card.context_menu_open();
                if !busy {
                    card.awake.go(0.0, FADE, theme::ease_out());
                    cx.notify();
                }
            });
        }));
    }
}
