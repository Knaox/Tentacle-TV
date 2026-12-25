//! L'ENTRÉE d'une rangée à l'écran — `useRowEntrance` : retenue dès son montage (titre et cartes
//! invisibles, leur place prise), jouée quand 20 % de sa piste est à l'écran (450 ms au plus
//! d'attente au bord bas de la fenêtre), une fois dans sa vie et une fois par contenu. Les règles
//! (temps, cascade, lots) : `motion::entrance`.
//!
//! Public pour une rangée qui n'est pas un `Rail` (les rangées de « Pour vous », `parcourir`) :
//! ```ignore
//! // `track` : le cadre de la piste, posé par un `canvas` à chaque dessin (comme `Rail`) ; `content` : la
//! // signature du contenu (les clés des cartes jointes) — un contenu revenu se pose sans mouvement.
//! self.entrance = entrance::advance(self.entrance, track.get(), !cartes.is_empty(), visibles, &content, window, cx);
//! entrance::header(self.entrance, titre); entrance::card(self.entrance, index, carte)
//! ```
use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{AnyElement, App, Bounds, Div, IntoElement, Pixels, SceneMove, Window, div, point, prelude::*, px};

use crate::motion::entrance::{self, CARD_ENTER, CARD_FROM, HEADER_ENTER, HEADER_FROM};
use crate::motion::{mover, timed};
use crate::theme;

/// `ENTRANCE_VISIBLE_RATIO`, `ENTRANCE_HOLD_MAX_MS`, `ENTRANCE_GIVE_UP_MS`.
const VISIBLE_RATIO: f32 = 0.2;
const HOLD_MAX: Duration = Duration::from_millis(450);
const GIVE_UP: Duration = Duration::from_secs(2);
/// Plus large que tout écran : seule la hauteur compte.
const FAR: f32 = 1.0e6;

#[derive(Clone, Copy, Debug)]
pub enum Entrance {
    /// Retenue : rien n'est montré (depuis quand ; depuis quand la piste effleure l'écran).
    Held {
        since: Instant,
        near: Option<Instant>,
    },
    /// En train de se jouer : le retard de lot, son départ, le nombre de cartes de la première vue.
    Playing {
        base_ms: f32,
        started: Instant,
        cards: usize,
    },
    Done,
}

impl Default for Entrance {
    fn default() -> Self {
        Self::new()
    }
}

impl Entrance {
    pub fn new() -> Self {
        Self::Held {
            since: Instant::now(),
            near: None,
        }
    }

    /// Retenue : rien n'en est montré, sa place seule.
    pub fn held(&self) -> bool {
        matches!(self, Self::Held { .. })
    }

    /// Plus rien ne bouge : la rangée est posée.
    pub fn settled(&self) -> bool {
        matches!(self, Self::Done)
    }
}

/// Le cadre de la piste, tel que la dernière image l'a posé.
pub type TrackBounds = Rc<Cell<Option<Bounds<Pixels>>>>;

/// La part de la piste visible dans la fenêtre (0 → 1).
fn visible_share(bounds: Bounds<Pixels>, window: &Window) -> f32 {
    let height = f32::from(bounds.size.height);
    if height <= 0.0 {
        return 0.0;
    }
    let top = f32::from(bounds.origin.y).max(0.0);
    let bottom = (f32::from(bounds.origin.y) + height).min(f32::from(window.viewport_size().height));
    ((bottom - top) / height).clamp(0.0, 1.0)
}

/// La sonde de la piste (un `canvas` couvrant) : elle relève son cadre et, la rangée encore RETENUE, la réveille quand la
/// piste touche la fenêtre, puis quand on en voit assez — la page qui défile ne re-rend pas une rangée (vue en cache) :
/// sans ces réveils elle restait invisible jusqu'au premier mouvement du pointeur (vu sous Windows, 18/11 : « Prochains
/// épisodes » vide, sa place prise, après un défilement à la molette).
///
/// ⚠️ Un réveil par passage, jamais un par image : elle réveillait la rangée, donc la page, tant que l'entrée durait.
pub fn track_probe(track: TrackBounds, rail: gpui::EntityId, state: Entrance) -> gpui::Canvas<()> {
    gpui::canvas(
        move |bounds, window, _| {
            track.set(Some(bounds));
            let Entrance::Held { near, .. } = state else { return };
            // La page qui la porte se refait quand la piste passe ce seuil : le bord, puis la part qu'il faut voir.
            let wanted = if near.is_some() { VISIBLE_RATIO } else { 0.0 };
            let edge = bounds.size.height * wanted;
            let seen = Bounds::from_corners(
                point(px(-FAR), edge),
                point(px(FAR), window.viewport_size().height - edge),
            );
            crate::carry::bound(bounds, seen, window);
            let share = visible_share(bounds, window);
            if share > 0.0 && share >= wanted {
                window.on_next_frame(move |_, cx| cx.notify(rail));
            }
        },
        |_, _, _, _| {},
    )
}

/// Le pas suivant de l'entrée : la jouer quand on peut la VOIR ; `content` dit le contenu de la
/// rangée (une rangée revenue avec le même contenu se pose sans mouvement).
pub fn advance(
    state: Entrance,
    bounds: Option<Bounds<Pixels>>,
    has_cards: bool,
    visible_cards: usize,
    content: &str,
    window: &mut Window,
    cx: &mut App,
) -> Entrance {
    match state {
        Entrance::Held { since, near } => {
            if !has_cards {
                return if since.elapsed() > GIVE_UP {
                    Entrance::Done
                } else {
                    state
                };
            }
            let share = bounds.map_or(0.0, |bounds| visible_share(bounds, window));
            let first = near.is_none() && share > 0.0;
            let near = if share > 0.0 {
                near.or(Some(Instant::now()))
            } else {
                None
            };
            let ready = share >= VISIBLE_RATIO || near.is_some_and(|at| at.elapsed() >= HOLD_MAX);
            if !ready {
                if first {
                    // Le bord bas de la fenêtre ne la retient pas plus longtemps que ça.
                    let rail = window.current_view();
                    cx.spawn(async move |cx| {
                        cx.background_executor().timer(HOLD_MAX).await;
                        cx.update(|cx| cx.notify(rail));
                    })
                    .detach();
                }
                return Entrance::Held { since, near };
            }
            match entrance::row_slot(content, cx) {
                // Mouvement réduit : posée d'emblée.
                Some(_) if cx.reduce_motion() => Entrance::Done,
                Some(base_ms) => {
                    let started = Instant::now();
                    play(base_ms, started, visible_cards, window, cx);
                    Entrance::Playing {
                        base_ms,
                        started,
                        cards: visible_cards,
                    }
                }
                None => Entrance::Done,
            }
        }
        Entrance::Playing {
            base_ms,
            started,
            cards,
        } => {
            if started.elapsed() >= lasts(base_ms, cards) {
                Entrance::Done
            } else {
                play(base_ms, started, cards, window, cx);
                state
            }
        }
        Entrance::Done => state,
    }
}

/// Toute l'entrée, de son départ à la dernière carte posée.
fn lasts(base_ms: f32, cards: usize) -> Duration {
    let spread = entrance::card_delays(cards).last().copied().unwrap_or(0.0);
    Duration::from_secs_f32((base_ms + spread) / 1000.0) + CARD_ENTER.max(HEADER_ENTER)
}

/// La clé du titre (`None`) ou d'une carte de l'entrée partie à `started`.
fn key(started: Instant, card: Option<usize>) -> u64 {
    mover::key(("rail.enter", started, card))
}

/// Le titre et les cartes se posent, sans que la rangée ni sa page se redessinent (`motion::timed`).
fn play(base_ms: f32, started: Instant, cards: usize, window: &mut Window, cx: &mut App) {
    let ease = theme::ease_out();
    let pose = |delay_ms: f32, enters: Duration, from: f32| -> timed::Pose {
        let (ease, delay) = (ease.clone(), Duration::from_secs_f32(delay_ms.max(0.0) / 1000.0));
        Rc::new(move |after: Duration| {
            let own = after.saturating_sub(delay).as_secs_f32() / enters.as_secs_f32();
            let (opacity, rise) = entrance::entrance_frame(ease(own.min(1.0)), from);
            SceneMove {
                shift: point(px(0.0), px(rise)),
                opacity,
                ..SceneMove::default()
            }
        })
    };
    let title = (key(started, None), pose(base_ms, HEADER_ENTER, HEADER_FROM));
    let delays = entrance::card_delays(cards).into_iter().enumerate();
    let cards_in =
        delays.map(|(index, delay)| (key(started, Some(index)), pose(base_ms + delay, CARD_ENTER, CARD_FROM)));
    let poses = std::iter::once(title).chain(cards_in).collect();
    timed::play(key(started, None), started, lasts(base_ms, cards), poses, window, cx);
}

/// Le titre de la rangée, selon l'entrée.
pub fn header(state: Entrance, header: Div) -> AnyElement {
    match state {
        Entrance::Held { .. } => header.opacity(0.0).into_any_element(),
        Entrance::Playing { started, .. } => mover::mover(key(started, None), header).into_any_element(),
        Entrance::Done => header.into_any_element(),
    }
}

/// Une carte de la piste (`index` : son rang), selon l'entrée.
pub fn card(state: Entrance, index: usize, card: AnyElement) -> AnyElement {
    match state {
        Entrance::Held { .. } => div().flex().flex_none().opacity(0.0).child(card).into_any_element(),
        Entrance::Playing { started, cards, .. } if index < cards => {
            let slot = div().flex().flex_none().child(card);
            mover::mover(key(started, Some(index)), slot).into_any_element()
        }
        _ => card,
    }
}
