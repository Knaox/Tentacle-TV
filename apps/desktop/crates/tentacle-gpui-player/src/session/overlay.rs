//! LES PASSAGES ET LA SUITE vus par l'habillage : ce que le moteur dit de montrer (bouton de saut et son décompte, carte
//! de la suite), et depuis quand — les décomptes s'y repèrent. Le moteur en tient le fil ; l'écran montre, et transmet
//! les gestes.

use std::time::Instant;

use gpui::{Context, Entity, Subscription};
use tentacle_client::{PlaybackOverlayGesture, PlaybackOverlayView, PlayerGesture};

use super::watch::{SessionNews, WatchSession};

pub struct Overlay {
    session: Entity<WatchSession>,
    pub view: Option<(PlaybackOverlayView, Instant)>,
    _news: Subscription,
}

impl Overlay {
    pub fn new(session: Entity<WatchSession>, cx: &mut Context<Self>) -> Self {
        let news = cx.subscribe(&session, |this: &mut Self, _, news: &SessionNews, cx| {
            if let SessionNews::Overlay(view) = news {
                this.view = Some((PlaybackOverlayView::clone(view), Instant::now()));
                cx.notify();
            }
        });
        Self {
            session,
            view: None,
            _news: news,
        }
    }

    /// L'habillage paraît ou se retire : un bouton de saut se replace, un décompte se tient.
    pub fn set_controls_visible(&mut self, visible: bool, cx: &mut Context<Self>) {
        self.session.read(cx).gesture(PlayerGesture::Controls { visible }, cx);
    }

    /// Un geste sur le bouton de saut ou la carte de la suite — d'ici, ou d'un membre de la salle.
    pub fn step(&mut self, gesture: PlaybackOverlayGesture, cx: &mut Context<Self>) {
        self.session.read(cx).gesture(PlayerGesture::Overlay { gesture }, cx);
    }
}
