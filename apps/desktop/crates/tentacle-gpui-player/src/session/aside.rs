//! LA MESURE DU DÉBIT, À CÔTÉ de la lecture. Le film est parti avec ce qu'on savait du lien (`link.rs`) ; chaque titre
//! remesure, comme avant, mais sans rien retenir : la mesure part une fois le film à l'écran — ou tout de suite,
//! quand on ne sait encore rien de ce lien.
//!
//! La qualité ne baisse en route que si c'est VRAIMENT nécessaire : la mesure dit que le lien ne porte pas ce film,
//! ET le film a calé. Il est donc déjà figé : le flux moins lourd reprend sur sa dernière image, rien n'est coupé.

use std::time::{Duration, Instant};

use futures_util::FutureExt;
use futures_util::future::{Either, select};
use gpui::{Context, Entity};

use super::auto_quality::{cap_for, measure};
use super::link;
use super::opening::{Opening, step};
use super::watch::WatchSession;
use crate::video::Player;

/// Le plus long qu'on attende le film avant de mesurer quand même.
const FILM_WAIT: Duration = Duration::from_secs(8);
const LOOK: Duration = Duration::from_millis(250);
/// De combien le film a avancé quand on le dit parti (secondes).
const MOVES: f64 = 0.12;
/// Un film figé depuis ce temps, sur un lien trop étroit, change de qualité.
const DRY: Duration = Duration::from_millis(1500);

#[derive(Default)]
pub(super) struct Aside {
    asked: bool,
    /// Ce que porte le lien, quand il ne porte pas ce film.
    narrow: Option<f64>,
    dry_since: Option<Instant>,
}

impl WatchSession {
    /// Une mesure par titre, lecture locale exceptée.
    pub(super) fn measure_aside(&mut self, cx: &mut Context<Self>) {
        let Some(Ok(watch)) = self.watch.clone().filter(|_| self.local.is_none()) else {
            return;
        };
        if std::mem::replace(&mut self.aside.asked, true) {
            return;
        }
        let client = self.client.clone();
        let blind = link::known(cx).is_none();
        cx.spawn(async move |this, cx| {
            let from = Instant::now();
            while !blind && from.elapsed() < FILM_WAIT {
                let moving = this.update(cx, |session, cx| {
                    let state = session.player.read(cx).state();
                    session.closed || (state.started && !state.buffering)
                });
                match moving {
                    Ok(true) => break,
                    Ok(false) => cx.background_executor().timer(LOOK).await,
                    Err(_) => return,
                }
            }
            // Pendant qu'elle dure, ce que le film reçoit de son côté : le lien porte les deux.
            let mut probe = measure(&client, &watch.item_id).boxed_local();
            let (mut received, mut looks) = (0.0, 0.0);
            let bps = loop {
                let pause = cx.background_executor().timer(LOOK).boxed_local();
                match select(probe, pause).await {
                    Either::Left((bps, _)) => break bps,
                    Either::Right(((), still)) => probe = still,
                }
                let now = this.update(cx, |session, cx| session.player.read(cx).state().input_bps);
                received += now.unwrap_or(0.0);
                looks += 1.0;
            };
            let Some(bps) = bps else { return };
            let film = if looks > 0.0 { received / looks } else { 0.0 };
            // Seule sur le lien : aucun flux n'était encore ouvert quand elle a fini.
            let alone = blind && this.update(cx, |session, _| !session.passed).unwrap_or(false);
            // Le film quitté entre-temps, ce qu'on a appris du lien sert au suivant.
            cx.update(|cx| link::learn(bps + film, alone, cx));
            let narrow = cap_for(&client, Some(bps + film), &watch.item).await.is_some();
            step("measured");
            let _ = this.update(cx, |session, cx| {
                session.aside.narrow = narrow.then_some(bps + film);
                session.follow_dry(cx);
            });
        })
        .detach();
    }

    /// Le film avance-t-il ? Sa position le dit : à la première image, mpv ne s'est pas encore figé pour se remplir.
    pub(super) fn follow_motion(&mut self, player: &Entity<Player>, cx: &mut Context<Self>) {
        let player = player.read(cx);
        let state = player.state();
        if state.seeking {
            if std::mem::take(&mut self.moved) {
                // Un saut hors de la réserve n'est pas une panne : il repart comme une ouverture.
                player.set_dry_reserve(self.reserve);
            }
            self.landed_at = None;
            return;
        }
        if !self.moved && state.buffering {
            // Le lien se voit à l'œuvre : ce que le film reçoit dit déjà s'il le porte largement.
            let enough = link::start_reserve(Some(state.input_bps), self.film_bps);
            if enough < self.reserve {
                self.reserve = enough;
                player.set_dry_reserve(enough);
            }
        }
        let Some(at) = state
            .position_seconds
            .filter(|_| !self.moved && state.started && state.is_playing())
        else {
            return;
        };
        if at > *self.landed_at.get_or_insert(at) + MOVES {
            self.moved = true;
            step("moves");
            // Une panne sèche, elle, se remplit pour de bon.
            player.set_dry_reserve(link::FULL_RESERVE);
        }
    }

    /// Le film a-t-il calé sur un lien trop étroit pour lui ? Alors, et alors seulement, il se rouvre moins lourd.
    pub(super) fn follow_dry(&mut self, cx: &mut Context<Self>) {
        let state = self.player.read(cx).state();
        let dry = self.passed && !state.paused && !state.seeking && (state.buffering || !state.started);
        if !dry {
            self.aside.dry_since = None;
            return;
        }
        let since = match self.aside.dry_since {
            Some(since) => since,
            None => {
                self.aside.dry_since = Some(Instant::now());
                // L'état peut ne plus bouger d'ici là : on revient voir.
                cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(DRY + LOOK).await;
                    let _ = this.update(cx, |session, cx| session.follow_dry(cx));
                })
                .detach();
                return;
            }
        };
        let lowers = self.auto && self.cap.is_none() && matches!(self.opening, Opening::Ready);
        let Some(bps) = self.aside.narrow.filter(|_| lowers && since.elapsed() >= DRY) else {
            return;
        };
        self.aside.narrow = None;
        let at = state.position_seconds.or(self.start).unwrap_or(0.0);
        // Il a calé : ce lien ne porte pas plus. L'ouverture qui suit choisit son palier d'après lui.
        link::learn(bps, true, cx);
        self.reopen(at, cx);
    }
}
