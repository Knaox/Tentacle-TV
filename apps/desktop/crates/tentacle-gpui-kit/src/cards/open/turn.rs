//! LAQUELLE EST OUVERTE : une seule carte dans l'app. Une carte dit que le pointeur y entre ou la quitte ;
//! celle-ci décide.
//!
//! Le relais est la raison d'être de ce fichier. L'ouverte se referme À L'INSTANT où sa voisine s'ouvre,
//! dans le même mouvement : la somme de leurs largeurs ne change pas, le bord droit de la voisine ne bouge
//! pas, le pointeur reste dessus. Refermée plus tôt, elle ferait glisser la rangée sous lui, et la carte
//! ouverte ne serait plus celle qu'il visait.
use std::time::Instant;

use gpui::{App, AppContext, Context, Entity, EntityId, Global, Task, WeakEntity};

use super::line::Lines;
use super::{DWELL, GRACE, GRID_DWELL, GRID_RELAY, RELAY};
use crate::cards::TitleCard;
use crate::cards::preview::gates;
use crate::cards::still::ASKED_GRACE;

#[derive(Default)]
pub struct OpenTurn {
    open: Option<WeakEntity<TitleCard>>,
    /// Celle que le pointeur vise, et sa minuterie.
    wanted: Option<WeakEntity<TitleCard>>,
    opening: Option<Task<()>>,
    closing: Option<Task<()>>,
    /// Quand la dernière s'est refermée.
    shut_at: Option<Instant>,
    /// Les lignes de grille qui se déroulent ou reviennent.
    lines: Lines,
}

struct Handle(Entity<OpenTurn>);

impl Global for Handle {}

pub fn turn(cx: &mut App) -> Entity<OpenTurn> {
    if let Some(handle) = cx.try_global::<Handle>() {
        return handle.0.clone();
    }
    let entity = cx.new(|_| OpenTurn::default());
    cx.set_global(Handle(entity.clone()));
    entity
}

/// Une carte retient-elle l'attention, ou l'a-t-elle retenue depuis `start` ? Ouverte, elle compte même
/// quand elle ne demande rien au moteur : pointeur sur ses boutons, aperçus coupés, défilement en cours.
pub fn watched_since(start: Instant, cx: &mut App) -> bool {
    let (turn, gates) = (turn(cx), gates::gates(cx));
    let turn = turn.read(cx);
    // Une navigation la referme sans passer par ici : c'est la carte qui dit si elle est ouverte.
    let open = turn.open.as_ref().and_then(WeakEntity::upgrade);
    open.is_some_and(|card| card.read(cx).is_open())
        || turn.shut_at.is_some_and(|at| at >= start)
        || gates.read(cx).wanted_since(start)
}

/// La carte ouverte de l'app, s'il y en a une : sa clé, et la largeur qu'elle a ouverte. Une piste qui dessine des
/// cartes sans les tenir (un emplacement) s'en sert pour la montrer entière.
pub fn opened(cx: &App) -> Option<(String, f32)> {
    let turn = cx.try_global::<Handle>()?.0.read(cx);
    let card = turn.open.as_ref()?.upgrade()?;
    let card = card.read(cx);
    card.is_open()
        .then(|| (card.key().to_owned(), f32::from(card.open_width())))
}

/// Les lignes de grille en mouvement.
pub(super) fn lines(cx: &App) -> Option<&Lines> {
    Some(&cx.try_global::<Handle>()?.0.read(cx).lines)
}

fn is(slot: &Option<WeakEntity<TitleCard>>, id: EntityId) -> bool {
    slot.as_ref().is_some_and(|card| card.entity_id() == id)
}

impl OpenTurn {
    /// Le pointeur est sur cette carte.
    pub fn enter(&mut self, card: &Entity<TitleCard>, cx: &mut Context<Self>) {
        self.closing = None;
        if is(&self.open, card.entity_id()) {
            // Revenu sur l'ouverte : la voisine visée en passant ne s'ouvre pas.
            self.wanted = None;
            self.opening = None;
            return;
        }
        if is(&self.wanted, card.entity_id()) {
            return;
        }
        let relay = self.open.as_ref().is_some_and(|open| open.upgrade().is_some());
        self.wanted = Some(card.downgrade());
        // Demandée par un geste : tout de suite.
        if card.read(cx).asked() {
            return self.settle(true, cx);
        }
        let delay = match (relay, card.read(cx).in_grid()) {
            (true, false) => RELAY,
            (true, true) => GRID_RELAY,
            (false, false) => DWELL,
            (false, true) => GRID_DWELL,
        };
        self.wait(delay, cx);
    }

    fn wait(&mut self, delay: std::time::Duration, cx: &mut Context<Self>) {
        self.opening = Some(cx.spawn(async move |turn, cx| {
            cx.background_executor().timer(delay).await;
            let _ = turn.update(cx, |turn, cx| turn.settle(false, cx));
        }));
    }

    /// Le pointeur est resté : elle s'ouvre, l'autre se referme. Pendant un défilement, ou sous une main qui ne
    /// fait que passer, on attend sa fin.
    fn settle(&mut self, asked: bool, cx: &mut Context<Self>) {
        self.opening = None;
        let gates = gates::gates(cx);
        let (moving, left) = (gates.read(cx).is_moving(), gates.read(cx).until_rest());
        if !asked && (moving || !left.is_zero()) {
            return self.wait(if moving { RELAY } else { left }, cx);
        }
        let Some(card) = self.wanted.take() else {
            return;
        };
        let before = self.open.replace(card.clone());
        if let Some(before) = before {
            let _ = before.update(cx, |card, cx| card.set_open(false, cx));
        }
        // Sa ligne se compte avec elle et celle qui se referme : sa place se choisit avant qu'aucune ne bouge.
        let lines = &self.lines;
        let _ = card.update(cx, |card, cx| card.choose_columns(lines, cx));
        self.lines.add(&card, cx);
        if card.update(cx, |card, cx| card.set_open(true, cx)).is_err() {
            self.open = None;
        }
    }

    /// Le pointeur a quitté cette carte.
    pub fn leave(&mut self, id: EntityId, cx: &mut Context<Self>) {
        if is(&self.wanted, id) {
            self.wanted = None;
            self.opening = None;
        }
        if is(&self.open, id) || (self.open.is_some() && self.wanted.is_none()) {
            let open = self.open.as_ref().and_then(WeakEntity::upgrade);
            let asked = open.is_some_and(|card| card.read(cx).asked());
            let grace = if asked { ASKED_GRACE } else { GRACE };
            self.closing = Some(cx.spawn(async move |turn, cx| {
                cx.background_executor().timer(grace).await;
                let _ = turn.update(cx, |turn, cx| {
                    turn.closing = None;
                    // Une voisine est visée : c'est elle qui refermera, en s'ouvrant.
                    if turn.wanted.is_none() {
                        turn.shut(cx);
                    }
                });
            }));
        }
    }

    /// Referme l'ouverte tout de suite (Échap, une fenêtre par-dessus, la page qui s'en va).
    pub fn shut(&mut self, cx: &mut Context<Self>) {
        self.closing = None;
        if let Some(open) = self.open.take() {
            self.shut_at = Some(Instant::now());
            let _ = open.update(cx, |card, cx| card.set_open(false, cx));
        }
    }
}
