//! LA VOLÉE : une grille dont l'ordre change se RANGE sous les yeux — chaque affiche vole de sa place d'avant à la
//! neuve, ce qui arrive paraît, ce qui part s'efface où il était. Un tri, un filtre, une vague de couleurs, un titre
//! retiré : la grille n'est jamais remplacée d'un coup.
//!
//! Seule la place MONTRÉE bouge (`motion::mover`) : la grille est posée tout de suite, donc cliquable tout de suite, et
//! aucune affiche ne se redessine. Un second ordre en plein vol : chacune repart d'où on la voit.
use std::cell::Cell;
use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;
use std::time::Duration;

use gpui::{App, Div, Entity, EntityId, Task, Window, div, prelude::*, px};
use tentacle_gpui_kit::cards::TitleCard;
use tentacle_gpui_kit::motion::mover::{self, Go, Pose, mover};
use tentacle_gpui_kit::motion::spring::{FLIGHT, FLIGHT_RISE, slowed};

use super::grid::{self, GAP, Over};

/// Une vague part du coin où l'on commence à lire : ce temps par rangée et par colonne, et pas plus en tout.
const RIPPLE: f32 = 0.011;
const LAST: f32 = 0.16;
/// Ce qui s'en va s'efface en ce temps, puis se retire.
const GONE: Duration = Duration::from_millis(420);

/// À moins de tant de l'écran, une rangée est construite à coup sûr (`near` : 480).
const CLOSE: f32 = 460.0;

/// Comment une grille est posée : ses colonnes, la largeur d'une affiche, le pas d'une rangée ; et la bande que
/// l'écran en montre (`top` : le haut de l'écran dans la grille).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Laid {
    pub columns: usize,
    pub card: f32,
    pub stride: f32,
    pub top: f32,
    pub view: f32,
}

impl Laid {
    fn place(&self, at: usize) -> (f32, f32) {
        let (row, column) = (at / self.columns, at % self.columns);
        (column as f32 * (self.card + GAP), row as f32 * self.stride)
    }

    fn seen(&self, y: f32) -> bool {
        y + self.stride > self.top && y < self.top + self.view
    }

    /// Une place hors de l'écran, ramenée juste au-delà de son bord : on en vient, on y va, sans traverser dix écrans.
    fn at_the_edge(&self, y: f32) -> f32 {
        y.clamp(self.top - self.stride * 1.15, self.top + self.view + self.stride * 0.15)
    }

    /// Les rangs que la grille CONSTRUIT : au-delà, une place vide (`near`). Une affiche qui part plus loin s'efface.
    fn built(&self, count: usize) -> Range<usize> {
        let first = ((self.top - CLOSE) / self.stride).ceil().max(0.0) as usize;
        let last = ((self.top + self.view + CLOSE) / self.stride).floor().max(0.0) as usize;
        (first * self.columns).min(count)..(last * self.columns).min(count)
    }

    /// Le retard d'une affiche dans la vague, d'après sa place à l'écran.
    fn ripple(&self, (x, y): (f32, f32)) -> Duration {
        let row = ((y - self.top) / self.stride).max(0.0);
        let column = x / (self.card + GAP);
        Duration::from_secs_f32(((row * 2.0 + column) * RIPPLE).min(LAST) * slowed())
    }
}

/// Ce que fait une affiche quand l'ordre change.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Step {
    /// Elle était là, décalée d'autant de sa place neuve : elle y vole.
    Flies(f32, f32),
    /// Elle n'était nulle part.
    Appears,
    /// Elle était à l'écran, à cette place : elle s'en va vers le haut, vers le bas, ou s'efface sur place (0).
    Leaves((f32, f32), f32),
}

/// Le plan d'une volée : le rang dans l'ordre neuf (ou dans l'ancien, pour celles qui partent), et ce qu'elle fait.
/// `built` : les rangs que la grille construira. PUR.
fn plan(
    (before, old): (&[EntityId], &Laid),
    after: &[EntityId],
    laid: &Laid,
    built: &Range<usize>,
) -> Vec<(usize, Step)> {
    let was: HashMap<EntityId, usize> = before.iter().copied().zip(0..).collect();
    let mut steps = Vec::new();
    for at in built.clone() {
        let Some(id) = after.get(at) else { break };
        let to = laid.place(at);
        match was.get(id).map(|at| old.place(*at)) {
            Some(from) if from == to => {}
            Some(from) if laid.seen(from.1) || laid.seen(to.1) => {
                // Une affiche posée hors de l'écran s'en va par son bord ; une qui en vient y entre.
                steps.push((at, Step::Flies(from.0 - to.0, laid.at_the_edge(from.1) - to.1)));
            }
            None if laid.seen(to.1) => steps.push((at, Step::Appears)),
            _ => {}
        }
    }
    let now: HashMap<EntityId, usize> = after.iter().copied().zip(0..).collect();
    for (at, id) in before.iter().enumerate() {
        let from = old.place(at);
        if !laid.seen(from.1) {
            continue;
        }
        match now.get(id) {
            Some(to) if built.contains(to) => {}
            Some(to) => {
                let away = if *to > at { 1.0 } else { -1.0 };
                steps.push((at, Step::Leaves(from, away)));
            }
            None => steps.push((at, Step::Leaves(from, 0.0))),
        }
    }
    steps
}

/// Une affiche qui s'en va : montrée où elle était, le temps de s'effacer.
struct Ghost {
    card: Entity<TitleCard>,
    at: (f32, f32),
}

pub struct Flock {
    /// Ce qui distingue ses affiches de celles d'une autre grille.
    salt: u64,
    order: Vec<EntityId>,
    /// L'ordre d'avant, pour retrouver celles qui partent.
    cards: Vec<Entity<TitleCard>>,
    laid: Option<Laid>,
    leaving: Vec<Ghost>,
    /// Elles sont effacées : elles ne se dessinent plus.
    gone: Rc<Cell<bool>>,
    sweep: Option<Task<()>>,
    /// La grille a fait attendre : ses premières affiches paraissent en vague.
    waited: bool,
}

impl Flock {
    pub fn new(owner: EntityId) -> Self {
        Self {
            salt: mover::key(("flock", owner)),
            order: Vec::new(),
            cards: Vec::new(),
            laid: None,
            leaving: Vec::new(),
            gone: Rc::default(),
            sweep: None,
            waited: false,
        }
    }

    /// Des places vides sont à l'écran, en attendant les affiches.
    pub fn waits(&mut self) {
        self.waited = true;
        (self.order, self.cards) = (Vec::new(), Vec::new());
    }

    fn key(&self, card: EntityId) -> u64 {
        mover::key((self.salt, card))
    }

    /// La grille, ses affiches en route vers leur place. À appeler au rendu, l'ordre neuf posé.
    pub fn grid(
        &mut self,
        cards: &[Entity<TitleCard>],
        laid: Laid,
        rows: Range<usize>,
        over: &Over,
        window: &mut Window,
        cx: &mut App,
    ) -> Div {
        if self.gone.take() {
            self.leaving.clear();
        }
        self.settle(cards, &laid, window, cx);
        let salt = self.salt;
        let ghosts = self.leaving.iter().map(|ghost| {
            div().absolute().left(px(ghost.at.0)).top(px(ghost.at.1)).child(mover(
                self.key(ghost.card.entity_id()),
                TitleCard::element(&ghost.card, cx),
            ))
        });
        let ghosts: Vec<Div> = ghosts.collect();
        let key: grid::Keyed = Rc::new(move |card| mover::key((salt, card)));
        // Dessous : ce qui s'en va ne couvre pas ce qui arrive.
        grid::poster_grid(cards, laid.columns, laid.stride, rows, over, Some(&key), ghosts)
    }

    fn settle(&mut self, cards: &[Entity<TitleCard>], laid: &Laid, window: &mut Window, cx: &mut App) {
        let order: Vec<EntityId> = cards.iter().map(Entity::entity_id).collect();
        let was = self.laid.replace(*laid).unwrap_or(*laid);
        // La fenêtre s'étire : les affiches la suivent sans voler ; une colonne de plus ou de moins, elles se rangent.
        if order == self.order && was.columns == laid.columns {
            return;
        }
        let before = std::mem::replace(&mut self.order, order);
        let old = std::mem::replace(&mut self.cards, cards.to_vec());
        let waited = std::mem::take(&mut self.waited);
        if before.is_empty() && !waited {
            return;
        }
        let built = laid.built(cards.len());
        // Une affiche rappelée pendant qu'elle s'effaçait repart d'où elle est.
        self.sweep = None;
        let called_back: HashMap<EntityId, (f32, f32)> = self
            .leaving
            .drain(..)
            .map(|ghost| (ghost.card.entity_id(), ghost.at))
            .collect();
        for (at, step) in plan((&before, &was), &self.order, laid, &built) {
            match step {
                Step::Flies(dx, dy) => {
                    let key = self.key(self.order[at]);
                    let far = (dx.hypot(dy) / 700.0).min(1.0);
                    let how = Go::with(FLIGHT).rising(FLIGHT_RISE).lifted(1.1 * far);
                    mover::resettle(key, (dx, dy), how.after(laid.ripple(laid.place(at))), window, cx);
                }
                Step::Appears if called_back.contains_key(&self.order[at]) => {
                    let (from, to) = (called_back[&self.order[at]], laid.place(at));
                    let key = self.key(self.order[at]);
                    mover::resettle(key, (from.0 - to.0, from.1 - to.1), Go::with(FLIGHT), window, cx);
                }
                Step::Appears => {
                    let from = Pose {
                        y: 26.0,
                        ..Pose::born(0.9)
                    };
                    let how = Go::with(FLIGHT).after(laid.ripple(laid.place(at)));
                    mover::leave_from(self.key(self.order[at]), from, how, window, cx);
                }
                Step::Leaves(from, away) => {
                    let to = Pose {
                        y: away * laid.stride * 0.8,
                        ..Pose::born(if away == 0.0 { 0.86 } else { 0.96 })
                    };
                    mover::go(self.key(before[at]), to, Go::with(FLIGHT), window, cx);
                    let card = old[at].clone();
                    self.leaving.push(Ghost { card, at: from });
                }
            }
        }
        self.sweep_later(window, cx);
    }

    /// Celles qui partent se retirent une fois effacées.
    fn sweep_later(&mut self, window: &mut Window, cx: &mut App) {
        if self.leaving.is_empty() {
            return;
        }
        let gone: Vec<u64> = self
            .leaving
            .iter()
            .map(|ghost| self.key(ghost.card.entity_id()))
            .collect();
        let (view, swept) = (window.current_view(), self.gone.clone());
        self.sweep = Some(window.spawn(cx, async move |cx| {
            cx.background_executor().timer(GONE.mul_f32(slowed())).await;
            let _ = cx.update(|window, cx| {
                for key in gone {
                    mover::forget(key, window, cx);
                }
                swept.set(true);
                cx.notify(view);
            });
        }));
    }
}

#[cfg(test)]
#[path = "flock_tests.rs"]
mod tests;
