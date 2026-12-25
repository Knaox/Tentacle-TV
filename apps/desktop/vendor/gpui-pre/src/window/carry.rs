//! TENTACLE (retouche n° 2) : LA VUE PORTÉE — une vue en cache qui n'a fait que BOUGER se rejoue, décalée, au lieu
//! de se reconstruire.
//!
//! GPUI ne rejoue une vue en cache que si rien n'a changé, sa place comprise : au défilement, toute la page se
//! refaisait à chaque image. Or une page qui défile ne montre rien de neuf, ailleurs. Une vue `carried` garde ce
//! qu'elle a peint SANS les découpes de ses parents (le cadre de la page), et se remontre à sa nouvelle place, sous
//! les découpes de l'instant. `Window::layout_bounds` arrondit tout décalage au pixel de l'écran : l'image est la
//! même, au pixel près, que si la vue s'était reconstruite.
//!
//! Elle se reconstruit quand son contenu change (`cx.notify()`, comme toute vue en cache), quand la fenêtre entière
//! se redessine, quand elle change de taille, d'opacité ou de style de texte hérité, et quand elle est sortie de la
//! course qu'un de ses éléments a permise (`Window::limit_carry` : une image à charger à l'approche, un calque
//! natif posé à sa place). `SETTLE` après son dernier mouvement, elle se reconstruit une fois : tout ce que ses
//! éléments relèvent de leur place (un ancrage, une zone) redevient exact.
use std::ops::Range;
use std::time::Duration;

use collections::FxHashSet;
use smallvec::SmallVec;

use super::Window;
use crate::{
    App, AppContext, Bounds, ContentMask, ElementId, Entity, EntityId, Pixels, Point, point, px, size,
};

/// Le repos après lequel une vue portée se reconstruit, une fois (au plus tard au double).
const SETTLE: Duration = Duration::from_millis(90);

/// La course permise depuis la dernière construction, par axe.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Room {
    x: (Pixels, Pixels),
    y: (Pixels, Pixels),
}

/// Au-delà de tout écran.
const FAR: Pixels = px(1.0e7);

impl Default for Room {
    fn default() -> Self {
        Self {
            x: (-FAR, FAR),
            y: (-FAR, FAR),
        }
    }
}

impl Room {
    pub(crate) fn allows(&self, drift: Point<Pixels>) -> bool {
        (self.x.0..=self.x.1).contains(&drift.x) && (self.y.0..=self.y.1).contains(&drift.y)
    }

    pub(crate) fn narrow(&mut self, other: Room) {
        self.x = (self.x.0.max(other.x.0), self.x.1.min(other.x.1));
        self.y = (self.y.0.max(other.y.0), self.y.1.min(other.y.1));
    }

    /// Ce qu'il en reste après `drift`.
    pub(crate) fn after(&self, drift: Point<Pixels>) -> Self {
        Self {
            x: (self.x.0 - drift.x, self.x.1 - drift.x),
            y: (self.y.0 - drift.y, self.y.1 - drift.y),
        }
    }
}

/// Les découpes d'une zone de saisie, de la vue portée la plus extérieure à la plus proche.
pub(crate) type Levels = SmallVec<[ContentMask<Pixels>; 2]>;

/// Ce que le pointeur touche dans une vue et qui se peint autrement pour lui : des rangs parmi ses zones de saisie.
pub(crate) type Touched = SmallVec<[usize; 4]>;

/// L'état des vues portées d'une fenêtre.
#[derive(Default)]
pub(crate) struct Carry {
    /// L'image en cours : une plage de l'image d'avant ne vaut qu'à la suivante.
    pub(crate) frame: u64,
    /// Toute la fenêtre se redessine (pas une vue en cache qui force ses enfants).
    pub(crate) refresh: bool,
    /// Pour chaque vue portée qu'on traverse : la découpe accumulée depuis son bord.
    pub(crate) levels: Levels,
    rooms: Vec<Room>,
    reused: FxHashSet<EntityId>,
    /// Les vues réveillées pour elles-mêmes (`cx.notify`), pas parce qu'une vue qu'elles contiennent l'est.
    pub(crate) told: FxHashSet<EntityId>,
    /// Ce que le pointeur touche à cette image et qui se peint autrement pour lui (rangs des zones de saisie).
    under: SmallVec<[usize; 8]>,
    /// Les vues rejouées où cela a changé : à repeindre à l'image suivante.
    pub(crate) relit: Vec<EntityId>,
    /// Les vues portées en cours de construction, la plus proche en dernier.
    pub(crate) building: Vec<EntityId>,
    moved: FxHashSet<EntityId>,
    /// Le compte de ses mouvements : immobile, il ne change plus.
    moves: u64,
    settling: bool,
}

/// Aucune découpe : tout ce que la vue peint est gardé, même hors de l'écran.
fn unbounded() -> ContentMask<Pixels> {
    ContentMask {
        bounds: Bounds::new(point(-FAR, -FAR), size(FAR * 2.0, FAR * 2.0)),
    }
}

impl Carry {
    pub(crate) fn begin_frame(&mut self, refresh: bool) {
        self.frame += 1;
        self.refresh = refresh;
        self.levels.clear();
        self.rooms.clear();
        self.reused.clear();
    }

    pub(crate) fn open_level(&mut self) {
        self.levels.push(unbounded());
    }

    pub(crate) fn close_level(&mut self) {
        self.levels.pop();
    }

    pub(crate) fn open_room(&mut self) {
        self.rooms.push(Room::default());
    }

    pub(crate) fn close_room(&mut self) -> Room {
        self.rooms.pop().unwrap_or_default()
    }

    /// Ce qui borne un élément borne toutes les vues portées qui le contiennent.
    pub(crate) fn narrow(&mut self, room: Room) {
        for open in &mut self.rooms {
            open.narrow(room);
        }
    }

    /// Bougées dans une vue rejouée d'un bloc : au repos, elles se reconstruiront avec elle.
    pub(crate) fn note_moved(&mut self, views: Vec<EntityId>) {
        self.moved.extend(views);
    }

    /// Dans une vue dont les zones de saisie sont à `hitboxes`.
    pub(crate) fn touched(&self, hitboxes: Range<usize>) -> Touched {
        let under = self.under.iter().filter(|at| hitboxes.contains(at));
        under.map(|at| at - hitboxes.start).collect()
    }

    pub(crate) fn note_reuse(&mut self, view: EntityId) {
        self.reused.insert(view);
    }
}

impl Window {
    /// Le numéro de l'image en cours : ce qui se compte « par image » s'y tient.
    pub fn frame_number(&self) -> u64 {
        self.carry.frame
    }

    /// La vue en cours de rendu, ou l'une de celles qui la contiennent jusqu'à la vue portée la plus proche (qui ne
    /// dépend que d'elle-même), a-t-elle du neuf ? Sinon, elle n'est refaite que pour une vue qu'elle contient, ou
    /// parce qu'elle a bougé : ce qu'elle dit aux autres n'a pas changé.
    pub fn told_anew(&self) -> bool {
        let told = |view: &EntityId| self.carry.told.contains(view);
        let stack = &self.rendered_entity_stack;
        let carried = self.carry.building.last();
        let edge = carried.and_then(|carried| stack.iter().rposition(|view| view == carried));
        self.carry.refresh || stack[edge.unwrap_or(0)..].iter().any(told)
    }

    /// Cette vue, pas encore posée à cette image, y est à refaire.
    pub fn redraw_view(&mut self, view: EntityId) {
        self.dirty_views.insert(view);
    }

    /// L'entité gardée sous `key`, tant que l'élément en cours se redessine. Contrairement à `use_keyed_state`, elle
    /// ne réveille pas la vue qui la pose.
    pub fn keep_entity<S: 'static>(
        &mut self,
        key: impl Into<ElementId>,
        cx: &mut App,
        init: impl FnOnce() -> S,
    ) -> Entity<S> {
        self.with_global_id(key.into(), |id, window| {
            window.with_element_state(id, |kept: Option<Entity<S>>, _| {
                let kept = kept.unwrap_or_else(|| cx.new(|_| init()));
                (kept.clone(), kept)
            })
        })
    }

    /// Ce qu'un élément permet à la vue portée qui le contient : se déplacer de `x` et de `y` depuis cette image sans
    /// le reconstruire. Une image pas encore demandée borne la course à l'endroit où elle le sera. Sans effet hors
    /// d'une vue portée.
    pub fn limit_carry(&mut self, x: Range<Pixels>, y: Range<Pixels>) {
        self.carry.narrow(Room {
            x: (x.start, x.end),
            y: (y.start, y.end),
        });
    }

    /// Cet élément doit être reconstruit dès qu'il bouge.
    pub fn never_carry(&mut self) {
        self.limit_carry(px(0.0)..px(0.0), px(0.0)..px(0.0));
    }

    /// Cette vue s'est-elle rejouée à cette image, sans se reconstruire ? À lire après sa mise en place.
    pub fn view_reused(&self, view: EntityId) -> bool {
        self.carry.reused.contains(&view)
    }

    /// La dernière zone de saisie posée est celle d'un élément qui se peint autrement sous le pointeur.
    pub(crate) fn watch_pointer(&mut self) {
        if let Some(hitbox) = self.next_frame.hitboxes.last_mut() {
            hitbox.lights = true;
        }
    }

    pub(crate) fn note_pointer(&mut self) {
        let hitboxes = self.next_frame.hitboxes.iter().enumerate();
        let under = hitboxes.filter(|(_, hitbox)| hitbox.lights && self.mouse_hit_test.ids.contains(&hitbox.id));
        self.carry.under = under.map(|(at, _)| at).collect();
    }

    /// Des vues rejouées ne sont plus éclairées comme elles se sont peintes : elles le seront à l'image suivante.
    pub(crate) fn relight(&mut self, views: impl IntoIterator<Item = EntityId>) {
        let before = self.carry.relit.len();
        self.carry.relit.extend(views);
        if self.carry.relit.len() > before {
            self.on_next_frame(|window, _| window.invalidator.set_dirty(true));
        }
    }

    /// La découpe gardée avec ce qui se peint : celle depuis la vue portée la plus proche, sinon toute la découpe.
    pub(crate) fn recorded_mask(&self) -> ContentMask<Pixels> {
        match self.carry.levels.last() {
            Some(level) => *level,
            None => self.content_mask(),
        }
    }

    /// Les zones de saisie rejouées à partir de `from` suivent leur vue : à leur place, sous les découpes de l'instant.
    pub(crate) fn move_hitboxes(&mut self, from: usize, by: Point<Pixels>) {
        let (depth, mask) = (self.carry.levels.len(), self.content_mask());
        for hitbox in &mut self.next_frame.hitboxes[from..] {
            hitbox.bounds.origin += by;
            let own = hitbox.levels.iter().skip(depth).map(|level| ContentMask {
                bounds: level.bounds + by,
            });
            let own: Levels = own.collect();
            hitbox.content_mask = own.iter().fold(mask, |mask, level| mask.intersect(level));
            hitbox.levels = self.carry.levels.iter().copied().chain(own).collect();
        }
    }

    /// Une vue vient d'être portée : au repos, elle se reconstruira.
    pub(crate) fn note_move(&mut self, view: EntityId, cx: &mut App) {
        self.carry.moved.insert(view);
        self.carry.moves += 1;
        if std::mem::replace(&mut self.carry.settling, true) {
            return;
        }
        self.spawn(cx, async move |cx| {
            loop {
                let Ok(before) = cx.update(|window, _| window.carry.moves) else {
                    break;
                };
                cx.background_executor().timer(SETTLE).await;
                let settled = cx.update(|window, cx| {
                    let carry = &mut window.carry;
                    if carry.moves != before {
                        return false;
                    }
                    carry.settling = false;
                    for view in std::mem::take(&mut carry.moved) {
                        cx.notify(view);
                    }
                    true
                });
                if settled.unwrap_or(true) {
                    break;
                }
            }
        })
        .detach();
    }
}
