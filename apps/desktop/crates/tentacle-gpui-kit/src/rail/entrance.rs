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
//! entrance::header(self.entrance, &id, titre); entrance::card(self.entrance, &id, index, carte)
//! ```
use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{AnyElement, App, Bounds, Div, IntoElement, Pixels, Window, div, point, prelude::*, px};

use crate::motion::entrance::{self, CARD_ENTER, CARD_FROM, HEADER_ENTER, HEADER_FROM};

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

/// La piste touche-t-elle la fenêtre (son réveil, `Rail::render`) ?
pub fn on_screen(bounds: Bounds<Pixels>, window: &Window) -> bool {
    visible_share(bounds, window) > 0.0
}

/// La sonde de la piste (un `canvas` couvrant) : elle relève son cadre à chaque image et, la rangée
/// encore RETENUE, la réveille à l'image suivante dès que la piste touche la fenêtre — la page qui
/// défile ne re-rend pas une rangée (vue en cache) : sans ce réveil elle restait invisible jusqu'au
/// premier mouvement du pointeur (vu sous Windows, 18/11 : « Prochains épisodes » vide, sa place
/// prise, après un défilement à la molette).
pub fn track_probe(track: TrackBounds, rail: gpui::EntityId, held: bool) -> gpui::Canvas<()> {
    gpui::canvas(
        move |bounds, window, _| {
            track.set(Some(bounds));
            if held {
                // Elle guette le moment où on la voit : la page qui la porte se refait quand elle entre à l'écran, pas
                // à chaque image — une seule rangée pas encore vue refaisait sinon toute la page qui défile.
                let screen =
                    Bounds::from_corners(point(px(-FAR), px(0.0)), point(px(FAR), window.viewport_size().height));
                crate::carry::bound(bounds, screen, window);
            }
            if held && on_screen(bounds, window) {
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
            let near = if share > 0.0 {
                near.or(Some(Instant::now()))
            } else {
                None
            };
            let ready = share >= VISIBLE_RATIO || near.is_some_and(|at| at.elapsed() >= HOLD_MAX);
            if !ready {
                if near.is_some() {
                    window.request_animation_frame();
                }
                return Entrance::Held { since, near };
            }
            match entrance::row_slot(content, cx) {
                Some(base_ms) => {
                    window.request_animation_frame();
                    Entrance::Playing {
                        base_ms,
                        started: Instant::now(),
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
            let spread = entrance::card_delays(cards).last().copied().unwrap_or(0.0);
            let total = Duration::from_secs_f32((base_ms + spread) / 1000.0) + CARD_ENTER;
            if started.elapsed() >= total {
                Entrance::Done
            } else {
                state
            }
        }
        Entrance::Done => state,
    }
}

/// Le titre de la rangée, selon l'entrée.
pub fn header(state: Entrance, id: &str, header: Div) -> AnyElement {
    match state {
        Entrance::Held { .. } => header.opacity(0.0).into_any_element(),
        Entrance::Playing { base_ms, .. } => entrance::enter(
            gpui::ElementId::Name(format!("rail-header-{id}").into()),
            header,
            base_ms,
            HEADER_ENTER,
            HEADER_FROM,
        )
        .into_any_element(),
        Entrance::Done => header.into_any_element(),
    }
}

/// Une carte de la piste (`index` : son rang), selon l'entrée.
pub fn card(state: Entrance, id: &str, index: usize, card: AnyElement) -> AnyElement {
    match state {
        Entrance::Held { .. } => div().flex().flex_none().opacity(0.0).child(card).into_any_element(),
        Entrance::Playing { base_ms, cards, .. } if index < cards => {
            let delay = entrance::card_delays(cards)[index];
            let slot = div().flex().flex_none().child(card);
            entrance::enter(
                gpui::ElementId::Name(format!("rail-card-{id}-{index}").into()),
                slot,
                base_ms + delay,
                CARD_ENTER,
                CARD_FROM,
            )
            .into_any_element()
        }
        _ => card,
    }
}
