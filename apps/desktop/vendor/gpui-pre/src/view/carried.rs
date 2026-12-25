//! TENTACLE (retouche n° 2) : la VUE PORTÉE (`window/carry.rs`), côté vue — ce qu'elle garde d'une image à l'autre, quand
//! elle se rejoue et quand elle se reconstruit, à une taille dite (`carried`) ou à sa hauteur naturelle
//! (`carried_whole`).
use std::any::TypeId;
use std::ops::Range;

use collections::FxHashSet;

use super::{ViewElementCacheKey, ViewElementState};
use crate::window::carry::{Room, Touched};
use crate::window::wake_trace::rebuilt;
use crate::{
    AnyElement, App, AvailableSpace, Bounds, ContentMask, EntityId, GlobalElementId, IntoElement, LayoutId,
    LineLayoutIndex, PaintIndex, ParentElement, Pixels, Point, PrepaintStateIndex, Style, Styled, TextStyle, Window, div,
    px, relative, size,
};

/// Ce qu'une vue en cache garde pour se rejouer ailleurs.
pub(super) struct Kept {
    view: EntityId,
    /// L'image dont ses plages parlent (`Carry::frame`), à la mise en place, et à la peinture ; 0 : aucune.
    frame: u64,
    pub(super) painted: u64,
    /// Peut-elle se rejouer ailleurs ? Ni calque flottant, ni bulle, ni champ de saisie : ils ont leur place à eux.
    free: bool,
    /// De combien elle a bougé depuis sa construction, ce qui lui est permis, et de combien à cette image.
    drift: Point<Pixels>,
    room: Room,
    pub(super) by: Point<Pixels>,
    /// Les lignes de texte mises en forme avant sa mise en place (`carried_whole`).
    lines: Option<Range<LineLayoutIndex>>,
    /// Ce que le pointeur y touchait quand elle s'est peinte.
    touched: Touched,
}

impl Kept {
    /// Construite à cette image.
    pub(super) fn here(view: EntityId, window: &Window) -> Self {
        Self {
            view,
            frame: window.carry.frame,
            painted: 0,
            free: false,
            drift: Point::default(),
            room: Room::default(),
            by: Point::default(),
            lines: None,
            touched: Touched::default(),
        }
    }

    pub(super) fn fresh(&self, window: &Window) -> bool {
        self.frame != 0 && self.frame + 1 == window.carry.frame
    }

    pub(super) fn stamp(&mut self, window: &Window) {
        self.frame = window.carry.frame;
        self.by = Point::default();
    }

    /// Sa peinture a fini : ce qu'elle permet, et si aucun champ de saisie n'y a pris place.
    pub(super) fn painted_in(&mut self, room: Room, no_field: bool) {
        self.room.narrow(room);
        self.free &= no_field;
    }
}

/// Une vue à sa hauteur naturelle, construite dès la mise en page.
pub(super) struct Laid {
    accessed: FxHashSet<EntityId>,
    /// Les états d'éléments lus à ce moment (leurs clés dans l'image en cours), et les lignes de texte.
    states: Range<usize>,
    lines: Range<LineLayoutIndex>,
    width: Pixels,
}

type Render<'a> = &'a mut dyn FnMut(&mut Window, &mut App) -> AnyElement;

fn at_width(width: Pixels) -> crate::Size<AvailableSpace> {
    size(AvailableSpace::Definite(width), AvailableSpace::MaxContent)
}

/// Une racine perd ses marges à la mise en page ; dans cette boîte, elles comptent dans la hauteur de la vue.
fn with_margins(element: AnyElement) -> AnyElement {
    div().w_full().flex().flex_col().child(element).into_any_element()
}

/// La mise en page d'une vue à sa hauteur naturelle : la hauteur d'avant si rien n'a changé ; sinon, construite et
/// mesurée à la largeur d'avant ; la première fois, comme une vue ordinaire.
pub(super) fn request_layout_whole(
    view: EntityId,
    id: &GlobalElementId,
    window: &mut Window,
    cx: &mut App,
    render: Render,
) -> (LayoutId, Option<AnyElement>, Option<Laid>) {
    let changed = window.carry.refresh || window.dirty_views.contains(&view);
    if changed {
        rebuilt(if window.carry.refresh { "la fenêtre entière" } else { "réveillée" });
    }
    let (known, fresh) = window.with_element_state::<ViewElementState, _>(id, |state, window| {
        let state = state.unwrap_or_else(|| unknown(view, Bounds::default(), window));
        ((state.cache_key.bounds.size, state.carry.fresh(window)), state)
    });
    let boxed = |height: Pixels, window: &mut Window, cx: &mut App| {
        let mut style = Style::default();
        style.size.width = relative(1.0).into();
        style.size.height = height.into();
        style.flex_shrink = 0.0;
        window.request_layout(style, None, cx)
    };
    if fresh && !changed {
        return (boxed(known.height, window, cx), None, None);
    }
    if known.width <= px(0.0) {
        let (layout_id, element) = window.with_rendered_view(view, |window| {
            window.carry.building.push(view);
            let mut element = with_margins(render(window, cx));
            let layout_id = element.request_layout(window, cx);
            window.carry.building.pop();
            (layout_id, element)
        });
        return (layout_id, Some(element), None);
    }
    let (states, lines) = (
        window.next_frame.accessed_element_states.len(),
        window.text_system().layout_index(),
    );
    let ((element, height), accessed) = cx.detect_accessed_entities(|cx| {
        window.with_rendered_view(view, |window| {
            window.carry.building.push(view);
            let mut element = with_margins(render(window, cx));
            let height = element.layout_as_root(at_width(known.width), window, cx).height;
            window.carry.building.pop();
            (element, height)
        })
    });
    let laid = Laid {
        accessed,
        states: states..window.next_frame.accessed_element_states.len(),
        lines: lines..window.text_system().layout_index(),
        width: known.width,
    };
    (boxed(height, window, cx), Some(element), Some(laid))
}

/// L'état d'une vue dont aucune image ne se rejoue.
fn unknown(view: EntityId, bounds: Bounds<Pixels>, window: &Window) -> ViewElementState {
    let mut carry = Kept::here(view, window);
    carry.frame = 0;
    ViewElementState {
        prepaint_range: PrepaintStateIndex::default()..PrepaintStateIndex::default(),
        paint_range: PaintIndex::default()..PaintIndex::default(),
        cache_key: ViewElementCacheKey {
            bounds,
            content_mask: ContentMask::default(),
            text_style: TextStyle::default(),
            opacity: 1.0,
        },
        accessed_entities: FxHashSet::default(),
        carry,
    }
}

/// La mise en place d'une vue construite dès la mise en page.
pub(super) fn prepaint_whole(
    view: EntityId,
    laid: Option<Laid>,
    id: &GlobalElementId,
    bounds: Bounds<Pixels>,
    mut element: AnyElement,
    window: &mut Window,
    cx: &mut App,
) -> Option<AnyElement> {
    window.with_element_state::<ViewElementState, _>(id, |_, window| {
        let Some(laid) = laid else {
            // La première fois : sa largeur est connue, elle se rejouera après la prochaine construction.
            element.prepaint(window, cx);
            return (Some(element), unknown(view, bounds, window));
        };
        if laid.width != bounds.size.width {
            element.layout_as_root(at_width(bounds.size.width), window, cx);
            window.on_next_frame(move |_, cx| cx.notify(view));
        }
        let key = ViewElementCacheKey {
            bounds,
            content_mask: window.content_mask(),
            text_style: window.text_style(),
            opacity: window.element_opacity(),
        };
        let (element, mut state) = record(view, key, window, cx, |window, cx| {
            // Lus à la mise en page, hors de la plage d'une vue : ils y entrent ici, sinon ils se perdraient au rejeu.
            let states = window.next_frame.accessed_element_states[laid.states].to_vec();
            window.next_frame.accessed_element_states.extend(states);
            element.prepaint_at(bounds.origin, window, cx);
            element
        });
        state.accessed_entities.extend(laid.accessed);
        state.carry.lines = Some(laid.lines);
        (element, state)
    })
}

/// La mise en place d'une vue portée : rejouée où elle est maintenant, ou reconstruite.
pub(super) fn prepaint_carried(
    (view, whole): (EntityId, bool),
    state: Option<ViewElementState>,
    key: ViewElementCacheKey,
    window: &mut Window,
    cx: &mut App,
    render: Render,
) -> (Option<AnyElement>, ViewElementState) {
    if let Some(mut state) = state
        && state.cache_key.bounds.size == key.bounds.size
        && state.cache_key.text_style == key.text_style
        && state.cache_key.opacity.to_bits() == key.opacity.to_bits()
        && !window.carry.refresh
        && !window.dirty_views.contains(&view)
    {
        let by = key.bounds.origin - state.cache_key.bounds.origin;
        let still = by == Point::default() && state.cache_key.content_mask == key.content_mask;
        let drift = state.carry.drift + by;
        if still || (state.carry.free && state.carry.room.allows(drift)) {
            if let Some(lines) = state.carry.lines.take() {
                let start = window.text_system().layout_index();
                window.text_system().reuse_layouts(lines);
                state.carry.lines = Some(start..window.text_system().layout_index());
            }
            let start = window.prepaint_index();
            let reused = state.prepaint_range.clone();
            window.reuse_prepaint(reused.clone());
            if !still {
                window.move_hitboxes(start.hitboxes_index, by);
            }
            cx.entities.extend_accessed(&state.accessed_entities);
            state.prepaint_range = start..window.prepaint_index();
            nested_prepaint(&reused, &state.prepaint_range, by, window);
            window.carry.narrow(state.carry.room.after(drift));
            window.carry.note_reuse(view);
            if by != Point::default() {
                window.note_move(view, cx);
            }
            state.carry.stamp(window);
            (state.carry.by, state.carry.drift, state.cache_key) = (by, drift, key);
            return (None, state);
        }
    }
    if !window.carry.refresh && !window.dirty_views.contains(&view) {
        rebuilt("sa taille, son style, ou la course permise");
    }
    let bounds = key.bounds;
    let available = if whole {
        at_width(bounds.size.width)
    } else {
        bounds.size.into()
    };
    record(view, key, window, cx, |window, cx| {
        let element = render(window, cx);
        let mut element = if whole { with_margins(element) } else { element };
        let height = element.layout_as_root(available, window, cx).height;
        // Sa hauteur a changé sans que la mise en page ait pu le voir : elle suit à l'image d'après.
        if whole && height != bounds.size.height {
            window.on_next_frame(move |_, cx| cx.notify(view));
        }
        element.prepaint_at(bounds.origin, window, cx);
        element
    })
}

/// Construit une vue portée, et relève ce qu'il faut pour la rejouer.
fn record(
    view: EntityId,
    key: ViewElementCacheKey,
    window: &mut Window,
    cx: &mut App,
    build: impl FnOnce(&mut Window, &mut App) -> AnyElement,
) -> (Option<AnyElement>, ViewElementState) {
    let start = window.prepaint_index();
    window.carry.open_level();
    window.carry.open_room();
    window.carry.building.push(view);
    let (element, accessed_entities) = cx.detect_accessed_entities(|cx| build(window, cx));
    window.carry.building.pop();
    let room = window.carry.close_room();
    window.carry.close_level();
    let end = window.prepaint_index();
    let mut carry = Kept::here(view, window);
    carry.free = start.deferred_draws_index == end.deferred_draws_index && start.tooltips_index == end.tooltips_index;
    carry.room = room;
    let state = ViewElementState {
        accessed_entities,
        prepaint_range: start..end,
        paint_range: PaintIndex::default()..PaintIndex::default(),
        cache_key: key,
        carry,
    };
    (Some(element), state)
}

/// Les vues en cache que contient une vue rejouée d'un bloc : leurs plages suivent la sienne, leur place aussi. Sans
/// cela elles se reconstruiraient toutes à sa prochaine construction.
pub(super) fn nested_prepaint(
    from: &Range<PrepaintStateIndex>,
    to: &Range<PrepaintStateIndex>,
    by: Point<Pixels>,
    window: &mut Window,
) {
    // Une plage rejouée à moitié (une police vient d'arriver) : elles se reconstruiront.
    if !to.end.follows(&from.end, &from.start, &to.start) {
        return;
    }
    let states = from.start.accessed_element_states_index..from.end.accessed_element_states_index;
    let now = window.carry.frame;
    let mut moved: Vec<EntityId> = Vec::new();
    each_nested(states, window, |state| {
        if state.carry.frame + 1 != now {
            return;
        }
        state.carry.frame = now;
        state.prepaint_range = state.prepaint_range.start.moved(&from.start, &to.start)
            ..state.prepaint_range.end.moved(&from.start, &to.start);
        if let Some(lines) = &mut state.carry.lines {
            let shift = |at: &LineLayoutIndex| at.moved(&from.start.line_layout_index, &to.start.line_layout_index);
            *lines = shift(&lines.start)..shift(&lines.end);
        }
        state.carry.by = Point::default();
        state.carry.drift = state.carry.drift + by;
        state.cache_key.bounds.origin += by;
        moved.push(state.carry.view);
    });
    if by != Point::default() {
        window.carry.note_moved(moved);
    }
}

/// Peinte à cette image, elle note ce que le pointeur y touche ; rejouée, elle se repeindra si ce n'est plus pareil.
pub(super) fn follow_pointer(state: &mut ViewElementState, painted: bool, window: &mut Window) {
    let (start, end) = (&state.prepaint_range.start, &state.prepaint_range.end);
    let touched = window.carry.touched(start.hitboxes_index..end.hitboxes_index);
    if touched != state.carry.touched {
        state.carry.touched = touched;
        window.relight((!painted).then_some(state.carry.view));
    }
}

/// De même, à la peinture.
pub(super) fn nested_paint(from: &Range<PaintIndex>, to: Range<PaintIndex>, window: &mut Window) {
    let states = from.start.accessed_element_states_index..from.end.accessed_element_states_index;
    let now = window.carry.frame;
    let whole = to.end.follows(&from.end, &from.start, &to.start);
    let mut unlit = Vec::new();
    let carry = std::mem::take(&mut window.carry);
    each_nested(states, window, |state| {
        if state.carry.painted + 1 != now {
            return;
        }
        if !whole {
            // Ses plages ne valent plus : d'aucune image.
            state.carry.frame = 0;
            return;
        }
        state.carry.painted = now;
        state.paint_range =
            state.paint_range.start.moved(&from.start, &to.start)..state.paint_range.end.moved(&from.start, &to.start);
        let (start, end) = (&state.prepaint_range.start, &state.prepaint_range.end);
        let touched = carry.touched(start.hitboxes_index..end.hitboxes_index);
        if touched != state.carry.touched {
            state.carry.touched = touched;
            unlit.push(state.carry.view);
        }
    });
    window.carry = carry;
    window.relight(unlit);
}

fn each_nested(states: Range<usize>, window: &mut Window, mut follow: impl FnMut(&mut ViewElementState)) {
    let frame = &mut window.rendered_frame;
    for key in &frame.accessed_element_states[states] {
        if key.1 != TypeId::of::<ViewElementState>() {
            continue;
        }
        let state = frame.element_states.get_mut(key);
        if let Some(Some(state)) = state.and_then(|state| state.inner.downcast_mut::<Option<ViewElementState>>()) {
            follow(state);
        }
    }
}
