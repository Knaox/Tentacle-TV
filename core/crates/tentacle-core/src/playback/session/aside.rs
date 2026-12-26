//! LA MESURE DU DÉBIT, À CÔTÉ de la lecture. Le film est parti avec ce qu'on savait du lien (`link`) ; chaque titre
//! remesure, sans rien retenir : la mesure part une fois le film à l'écran — ou tout de suite, quand on ne sait encore
//! rien de ce lien.
//!
//! La qualité ne baisse en route que si c'est VRAIMENT nécessaire : la mesure dit que le lien ne porte pas ce film, ET
//! le film a calé. Il est donc déjà figé : le flux moins lourd reprend sur sa dernière image, rien n'est coupé.

use std::cell::Cell;
use std::rc::Rc;

use super::link;
use super::order::PlayerOrder;
use super::quality::cap_for;
use super::seat::Seat;
use super::view::PlayerOpening;
use crate::context::CoreContext;
use crate::playback::plan::{bitrate_for_item, measure_bitrate};
use crate::playback::watch::WatchItem;

/// Le plus long qu'on attende le film avant de mesurer quand même.
const FILM_WAIT_MS: u64 = 8_000;
const LOOK_MS: u64 = 250;
/// Le plus long qu'une mesure dure : elle ne retient personne.
const MEASURE_MS: f64 = 12_000.0;
/// De combien le film a avancé quand on le dit parti (secondes).
const MOVES: f64 = 0.12;
/// Un film figé depuis ce temps, sur un lien trop étroit, change de qualité.
const DRY_MS: u64 = 1_500;

pub(super) struct Aside {
    asked: bool,
    /// Ce que porte le lien, quand il ne porte pas ce film.
    narrow: Option<f64>,
    dry_since: Option<u64>,
    /// Un flux a été remis au lecteur.
    pub passed: bool,
    /// Le film avance : jusque-là, sa réserve de départ ; ensuite, la pleine.
    moved: bool,
    /// L'instant du film à sa première image, ou à l'arrivée d'un saut.
    landed_at: Option<f64>,
    reserve: f64,
    /// Le débit du flux ouvert ; `None` : inconnu, ou une salle, qui garde sa pleine réserve.
    film_bps: Option<f64>,
}

impl Default for Aside {
    fn default() -> Self {
        Self {
            asked: false,
            narrow: None,
            dry_since: None,
            passed: false,
            moved: false,
            landed_at: None,
            reserve: link::FULL_RESERVE,
            film_bps: None,
        }
    }
}

impl Aside {
    /// Un flux s'ouvre, avec cette réserve de départ.
    pub fn opens(&mut self, film_bps: Option<f64>, reserve: f64) {
        self.film_bps = film_bps;
        self.reserve = reserve;
        self.moved = false;
        self.landed_at = None;
        self.passed = true;
    }
}

/// Mesure le débit pour ce titre et attend le résultat : jamais sur le chemin d'une ouverture.
async fn measure(context: &CoreContext, item_id: &str) -> Option<f64> {
    let measured = bitrate_for_item(context, item_id, Some(MEASURE_MS)).await;
    if measured.bitrate.is_some() {
        return measured.bitrate;
    }
    // Le premier titre d'un lancement n'attend pas la mesure en vol : on la rejoint.
    measure_bitrate(context).await
}

impl Seat {
    /// Une mesure par titre, lecture locale exceptée.
    pub(super) fn measure_aside(&self) {
        let watch = self.with(|session| {
            let watch = session.watch()?.clone();
            let asked = session.kept.is_some() || std::mem::replace(&mut session.aside.asked, true);
            (!asked).then_some(watch)
        });
        if let Some(watch) = watch.flatten() {
            let seat = self.clone();
            self.spawn(async move { seat.measure_beside(&watch).await });
        }
    }

    async fn measure_beside(&self, watch: &WatchItem) {
        let blind = link::known(&self.context).await.is_none();
        let from = self.clock();
        while !blind && self.clock().saturating_sub(from) < FILM_WAIT_MS {
            match self.with(|session| session.facts.started && !session.facts.buffering) {
                Some(true) => break,
                Some(false) => self.context.timers.wait(LOOK_MS).await,
                None => return,
            }
        }
        // Pendant qu'elle dure, ce que le film reçoit de son côté : le lien porte les deux.
        let seen = Rc::new(Cell::new((0.0, 0.0)));
        let (sampled, seat) = (seen.clone(), self.clone());
        let sampling = self.context.timers.every(LOOK_MS, move || {
            let (received, looks) = sampled.get();
            let now = seat.with(|session| session.facts.input_bps).unwrap_or(0.0);
            sampled.set((received + now, looks + 1.0));
        });
        let measured = measure(&self.context, &watch.item_id).await;
        sampling.cancel();
        let Some(bps) = measured else { return };
        let (received, looks) = seen.get();
        let film = if looks > 0.0 { received / looks } else { 0.0 };
        // Seule sur le lien : aucun flux n'était encore ouvert quand elle a fini.
        let alone = blind && self.with(|session| !session.aside.passed).unwrap_or(false);
        // Le film quitté entre-temps, ce qu'on a appris du lien sert au suivant.
        link::learn(&self.context, bps + film, alone).await;
        let narrow = cap_for(Some(bps + film), &watch.item).is_some();
        self.with(|session| session.aside.narrow = narrow.then_some(bps + film));
        self.follow_dry();
    }

    /// Le film avance-t-il ? Sa position le dit : à la première image, le lecteur ne s'est pas encore figé pour se
    /// remplir. Sa réserve de départ laisse alors place à la pleine.
    pub(super) fn follow_motion(&self) {
        let reserve = self.with(|session| {
            let (facts, aside) = (&session.facts, &mut session.aside);
            if facts.seeking {
                aside.landed_at = None;
                // Un saut hors de la réserve n'est pas une panne : il repart comme une ouverture.
                return std::mem::take(&mut aside.moved).then_some(aside.reserve);
            }
            let mut set = None;
            if !aside.moved && facts.buffering {
                // Le lien se voit à l'œuvre : ce que le film reçoit dit déjà s'il le porte largement.
                let enough = link::start_reserve(Some(facts.input_bps), aside.film_bps);
                if enough < aside.reserve {
                    aside.reserve = enough;
                    set = Some(enough);
                }
            }
            let moving = !aside.moved && facts.started && facts.is_playing();
            let at = facts.position_seconds.filter(|_| moving)?;
            if at > *aside.landed_at.get_or_insert(at) + MOVES {
                aside.moved = true;
                // Une panne sèche, elle, se remplit pour de bon.
                set = Some(link::FULL_RESERVE);
            }
            set
        });
        if let Some(seconds) = reserve.flatten() {
            self.order(PlayerOrder::Tune {
                seek_backoff_seconds: None,
                reserve_seconds: Some(seconds),
            });
        }
    }

    /// Le film a-t-il calé sur un lien trop étroit pour lui ? Alors, et alors seulement, il se rouvre moins lourd.
    pub(super) fn follow_dry(&self) {
        let now = self.clock();
        enum Next {
            LookAgain,
            Lower { at: f64, bps: f64 },
        }
        let next = self.with(|session| {
            let facts = &session.facts;
            let dry = session.aside.passed && !facts.paused && !facts.seeking && (facts.buffering || !facts.started);
            if !dry {
                session.aside.dry_since = None;
                return None;
            }
            let Some(since) = session.aside.dry_since else {
                session.aside.dry_since = Some(now);
                return Some(Next::LookAgain);
            };
            let lowers = session.auto && session.cap.is_none() && session.opening == PlayerOpening::Ready;
            if !lowers || now.saturating_sub(since) < DRY_MS {
                return None;
            }
            let bps = session.aside.narrow.take()?;
            let at = session.position().or(session.start).unwrap_or(0.0);
            Some(Next::Lower { at, bps })
        });
        let seat = self.clone();
        match next.flatten() {
            // L'état peut ne plus bouger d'ici là : on revient voir.
            Some(Next::LookAgain) => self.spawn(async move {
                seat.context.timers.wait(DRY_MS + LOOK_MS).await;
                seat.follow_dry();
            }),
            // Il a calé : ce lien ne porte pas plus. L'ouverture qui suit choisit son palier d'après lui.
            Some(Next::Lower { at, bps }) => self.spawn(async move {
                link::learn(&seat.context, bps, true).await;
                seat.reopen(at);
            }),
            None => {}
        }
    }
}
