//! Le FONDU de survol d'Octave (`transition-colors duration-150` des rangées, du rail, des tuiles) :
//! GPUI change une couleur d'un coup ; ici, l'élément dit son survol (`on_hover`), la page se
//! redessine image par image le temps du fondu (et rien au repos), la couleur se mêle au prorata.
//! Un seul suivi pour l'app (`HoverTrack`). Un survol ne réveille que la vue où son élément se dessine : une rangée
//! (`carry::cell`), le rail — pas la page.

use std::cell::RefCell;
use std::collections::HashMap;
use std::time::Duration;

use gpui::{App, AppContext, Context, Entity, EntityId, Global, Rgba, SharedString, Subscription, Window};

use super::hover::HoverTrack;

/// `--duration-hover` (150 ms dans la classe Tailwind `duration-150`).
pub const SPAN: Duration = Duration::from_millis(150);

struct Fades {
    track: HoverTrack,
    tick: Entity<FadeTick>,
    /// La vue où chaque élément s'est dessiné en dernier.
    homes: RefCell<HashMap<SharedString, EntityId>>,
}

/// Ce que la page observe : un survol a changé.
pub struct FadeTick;

impl Global for Fades {}

fn fades(cx: &mut App) -> &mut Fades {
    if !cx.has_global::<Fades>() {
        let tick = cx.new(|_| FadeTick);
        cx.set_global(Fades {
            track: HoverTrack::default(),
            tick,
            homes: RefCell::default(),
        });
    }
    cx.global_mut::<Fades>()
}

pub fn observe<V: 'static>(cx: &mut Context<V>) -> Subscription {
    let tick = fades(cx).tick.clone();
    cx.observe(&tick, |_, _, cx| cx.notify())
}

/// Réveille la page (un état d'Octave a changé hors de toute vue).
pub fn poke(cx: &mut App) {
    let tick = fades(cx).tick.clone();
    cx.notify(tick.entity_id());
}

/// Le pointeur entre dans `key` ou en sort.
pub fn hovered(key: &SharedString, on: bool, cx: &mut App) {
    let fades = fades(cx);
    let mut moving: Vec<SharedString> = fades.track.moving().cloned().collect();
    if !fades.track.set(key, on) {
        return;
    }
    moving.extend(fades.track.moving().cloned());
    let known = fades.homes.get_mut();
    let mut homes: Vec<EntityId> = moving.iter().filter_map(|key| known.get(key).copied()).collect();
    homes.sort_unstable();
    homes.dedup();
    for home in homes {
        cx.notify(home);
    }
}

/// L'avancée du survol de `key` (0 à 1, courbe CSS `ease`), une image de plus tant qu'il bouge.
pub fn amount(key: &SharedString, window: &mut Window, cx: &App) -> f32 {
    let Some(fades) = cx.try_global::<Fades>() else {
        return 0.0;
    };
    let home = window.current_view();
    let known = fades.homes.borrow().get(key) == Some(&home);
    if !known {
        fades.homes.borrow_mut().insert(key.clone(), home);
    }
    let raw = fades.track.amount(key, SPAN, window);
    (tentacle_gpui_kit::theme::ease_css())(raw)
}

/// `base` vers `over` au prorata (`over` posé PAR-DESSUS : son alpha × l'avancée).
pub fn over(over: Rgba, amount: f32) -> Rgba {
    Rgba {
        a: over.a * amount.clamp(0.0, 1.0),
        ..over
    }
}

/// Une couleur de texte qui passe de `from` à `to`.
pub fn mix(from: Rgba, to: Rgba, amount: f32) -> Rgba {
    let t = amount.clamp(0.0, 1.0);
    Rgba {
        r: from.r + (to.r - from.r) * t,
        g: from.g + (to.g - from.g) * t,
        b: from.b + (to.b - from.b) * t,
        a: from.a + (to.a - from.a) * t,
    }
}
