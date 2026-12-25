//! CE QUI BOUGE dans l'écoute (25/12). Rien n'y apparaît d'un coup : la pochette VIENT de la barre de lecture, où on l'a
//! touchée ; un titre chasse l'autre, du côté où l'on va ; la suite AVANCE d'un rang ; la file prend la place de la
//! suite et la lui rend. Des mobiles (`motion::mover`) : la page n'est pas reconstruite pendant qu'ils bougent.
use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{App, Bounds, EntityId, Global, Pixels, Window, canvas, prelude::*};
use tentacle_gpui_kit::motion::mover::{self, Go, Pose};
use tentacle_gpui_kit::motion::spring::{SLIDE, VOYAGE};
use tentacle_gpui_kit::motion::swap::{Swap, Turn};

use crate::components::cover_turn::CoverTurn;
use crate::data::models::Track;
use crate::player::state::QueueEntry;

/// Une ligne de la suite entre après la précédente.
const STAGGER: Duration = Duration::from_millis(32);
/// La course d'un mot qui entre, d'un mot qui sort ; celle de la file et de la suite.
const WORDS: (f32, f32) = (30.0, -22.0);
const ASIDE: f32 = 28.0;
/// Une pochette touchée il y a plus longtemps ne mène plus ici.
const FRESH: Duration = Duration::from_millis(800);

/// D'où l'écoute s'ouvre : la pochette de la barre de lecture, à l'instant où on l'a touchée.
struct Launch(Bounds<Pixels>, Instant);

impl Global for Launch {}

/// La pochette de la barre, touchée : l'écoute s'ouvrira d'elle.
pub fn launch_from(place: Bounds<Pixels>, cx: &mut App) {
    cx.set_global(Launch(place, Instant::now()));
}

fn take_launch(cx: &mut App) -> Option<Bounds<Pixels>> {
    if !cx.has_global::<Launch>() {
        return None;
    }
    let Launch(place, at) = cx.remove_global::<Launch>();
    (at.elapsed() < FRESH).then_some(place)
}

/// La pose de la grande pochette quand elle a la place de la petite. PUR.
fn flight(from: Bounds<Pixels>, to: Bounds<Pixels>) -> Pose {
    let (away, wide) = (from.center() - to.center(), f32::from(to.size.width).max(1.0));
    Pose {
        x: f32::from(away.x),
        y: f32::from(away.y),
        scale: f32::from(from.size.width) / wide,
        ..Pose::REST
    }
}

/// Le titre demandé est-il de ceux qui venaient ? Alors on avance ; sinon on revient. PUR.
fn goes_forward(track: &str, coming: &[(String, String)]) -> bool {
    coming.iter().any(|(_, key)| key == track)
}

/// De combien de rangs chaque ligne vient : `None`, elle n'était pas là. PUR.
fn ranks(before: &[(String, String)], now: &[(String, String)]) -> Vec<Option<i32>> {
    let place = |uid: &str| before.iter().position(|(known, _)| known == uid);
    let from = |(rank, (uid, _)): (usize, &(String, String))| Some(place(uid)? as i32 - rank as i32);
    now.iter().enumerate().map(from).collect()
}

pub(super) struct Moves {
    owner: EntityId,
    pub words: Swap<Track>,
    /// La file entière, ou la suite.
    pub side: Swap<bool>,
    pub cover: CoverTurn,
    /// La suite au dernier dessin : l'identité de chaque ligne, celle de son titre. `None` : elle n'était pas montrée.
    coming: Option<Vec<(String, String)>>,
    launch: Rc<Cell<Option<Bounds<Pixels>>>>,
    opened: bool,
}

impl Moves {
    pub fn new(owner: EntityId, cx: &mut App) -> Self {
        Self {
            owner,
            words: Swap::new(owner, "words"),
            side: Swap::new(owner, "side"),
            cover: CoverTurn::new(owner, "listening"),
            coming: None,
            launch: Rc::new(Cell::new(take_launch(cx))),
            opened: false,
        }
    }

    /// La clé d'un morceau de l'écoute : `art`, `foot`, ou une ligne de la suite.
    pub fn key(&self, part: &str) -> u64 {
        mover::key(("listening", self.owner, part))
    }

    /// Au rendu, avant de dessiner : ce qui a changé depuis la dernière fois se met en route. `line` : le pas d'une
    /// ligne de la suite, en points.
    pub fn follow(
        &mut self,
        track: &Track,
        queue_open: bool,
        coming: &[QueueEntry],
        line: f32,
        window: &mut Window,
        cx: &mut App,
    ) {
        let opening = !std::mem::replace(&mut self.opened, true);
        let forward = self.coming.as_ref().is_none_or(|known| goes_forward(&track.key, known));
        let way = if forward { 1.0 } else { -1.0 };
        let gone = |y: f32| Pose {
            y: y * way,
            ..Pose::born(1.0)
        };
        let turn = Turn {
            enters: gone(WORDS.0),
            leaves: gone(WORDS.1),
            how: Go::with(SLIDE),
            born: gone(WORDS.0),
        };
        self.words
            .follow(Some((track.key.as_str(), track.clone())), turn, window, cx);
        let aside = |x: f32| Pose { x, ..Pose::born(1.0) };
        let turn = Turn {
            enters: aside(ASIDE),
            leaves: aside(-ASIDE),
            how: Go::with(SLIDE),
            born: aside(ASIDE),
        };
        let shown = if queue_open { "queue" } else { "next" };
        self.side.follow(Some((shown, queue_open)), turn, window, cx);

        let now: Vec<_> = coming
            .iter()
            .map(|entry| (entry.uid.clone(), entry.track.key.clone()))
            .collect();
        if let Some(before) = &self.coming
            && *before != now
        {
            for ((uid, _), from) in now.iter().zip(ranks(before, &now)) {
                let key = self.key(uid);
                match from {
                    Some(0) => {}
                    Some(ranks) => mover::resettle(key, (0.0, ranks as f32 * line), Go::with(SLIDE), window, cx),
                    None => mover::leave_from(key, gone(line * 0.7), Go::with(SLIDE), window, cx),
                }
            }
        }
        if opening {
            self.open(&now, window, cx);
        }
        self.coming = (!queue_open).then_some(now);
    }

    /// L'écoute s'ouvre : sa pochette vole depuis la barre (`flies`), le reste monte à sa place.
    fn open(&self, coming: &[(String, String)], window: &mut Window, cx: &mut App) {
        let below = |y: f32| Pose { y, ..Pose::born(1.0) };
        let how = |rank: u32| Go::with(SLIDE).after(STAGGER * rank);
        if self.launch.get().is_none() {
            mover::leave_from(self.key("art"), Pose::born(0.94), Go::with(SLIDE), window, cx);
        }
        mover::leave_from(self.words.key(), below(WORDS.0), how(2), window, cx);
        mover::leave_from(self.key("foot"), below(WORDS.0), how(1), window, cx);
        for (rank, (uid, _)) in coming.iter().enumerate() {
            mover::leave_from(self.key(uid), below(WORDS.0), how(2 + rank as u32), window, cx);
        }
    }

    /// Posé dans la grande pochette : sa place connue, elle part de la petite.
    pub fn flies(&self) -> impl IntoElement + use<> {
        let (launch, key) = (self.launch.clone(), self.key("art"));
        let start = move |place: Bounds<Pixels>, window: &mut Window, cx: &mut App| {
            if let Some(from) = launch.take() {
                mover::leave_from(key, flight(from, place), Go::with(VOYAGE), window, cx);
            }
        };
        canvas(start, |_, (), _, _| {}).absolute().inset_0().size_full()
    }
}

#[cfg(test)]
mod tests {
    use gpui::{point, px, size};

    use super::*;

    fn lines(names: &[&str]) -> Vec<(String, String)> {
        names
            .iter()
            .map(|name| ((*name).to_owned(), format!("jf:{name}")))
            .collect()
    }

    #[test]
    fn the_big_cover_starts_exactly_over_the_small_one() {
        let small = Bounds::new(point(px(252.0), px(1000.0)), size(px(56.0), px(56.0)));
        let big = Bounds::new(point(px(260.0), px(150.0)), size(px(448.0), px(448.0)));
        let pose = flight(small, big);
        assert_eq!(pose.scale, 0.125);
        // Autour de son milieu : il tombe sur celui de la petite.
        assert_eq!(f32::from(big.center().x) + pose.x, f32::from(small.center().x));
        assert_eq!(f32::from(big.center().y) + pose.y, f32::from(small.center().y));
    }

    #[test]
    fn the_next_title_moves_the_list_up_by_one() {
        let (before, now) = (lines(&["b", "c", "d"]), lines(&["c", "d", "e"]));
        assert_eq!(ranks(&before, &now), vec![Some(1), Some(1), None]);
        assert!(goes_forward("jf:b", &before), "il venait : on avance");
        assert!(!goes_forward("jf:a", &before), "il est derrière : on revient");
        assert_eq!(ranks(&now, &before), vec![None, Some(-1), Some(-1)]);
        assert_eq!(ranks(&before, &before), vec![Some(0); 3]);
    }
}
