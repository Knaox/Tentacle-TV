//! LES SAISONS du rayon : leurs noms sur une ligne, un trait clair sous celle qu'on montre — il glisse de l'une à
//! l'autre. Et ce qui les amène où il faut : la saison montrée ramenée au centre si elle sort de la bande (`reveal`),
//! les flèches de bord au survol, du côté qui déborde.
use std::sync::Arc;
use std::time::Instant;

use gpui::{
    AnyElement, App, Bounds, Div, ElementId, InteractiveElement, IntoElement, ParentElement, Pixels, Point,
    ScrollHandle, SharedString, Stateful, StatefulInteractiveElement, Styled, Window, div, point, px,
};
use tentacle_client::PlaybackEpisodesSeason;
use tentacle_gpui_kit::motion::spring::{Clock, Spring, Sprung};
use tentacle_gpui_kit::theme::WEIGHT_650;
use tentacle_gpui_kit::wheel::HorizontalTrack;
use tentacle_gpui_kit::{Icon, bench, device, icon, motion, theme};

use super::shelf::HEAD;
use super::tokens::{HOVER, INLINE, fg, ink, ink_hover};

/// La largeur d'un bord : une saison qui s'y trouve n'est pas « visible » (`EDGE`).
const EDGE: f32 = 64.0;
/// Une bande déborde au-delà de ceci (`EDGE_EPSILON`).
const EPSILON: f32 = 4.0;
/// Le trait : son épaisseur, et le ressort qui le mène.
const RULE: f32 = 3.0;
const GLIDE: Spring = Spring::new(0.36, 1.0);
/// Le côté d'une flèche : celles des images, celles des saisons.
pub const ARROWS: (f32, f32) = (44.0, 28.0);

/// La bande : elle défile de côté, suivie par `handle`.
pub fn strip(id: &'static str, handle: &ScrollHandle) -> Stateful<Div> {
    div()
        .id(id)
        .h(px(HEAD))
        // Le premier nom s'aligne sur la première image.
        .px(INLINE - px(TAB_PAD))
        .flex()
        .horizontal_track()
        .track_scroll(handle)
}

const TAB_PAD: f32 = 12.0;
/// Ce que `horizontal_track` pose dans la bande avant le premier nom : son repère, invisible.
const PROBES: usize = 1;

/// Une saison : son nom. Le point dit celle de l'épisode en cours.
pub fn season_tab(season: &PlaybackEpisodesSeason, selected: bool, window: &mut Window, cx: &mut App) -> Stateful<Div> {
    let id = ElementId::Name(format!("player-season-{}", season.id).into());
    let key = |scope: &'static str| ElementId::NamedChild(Arc::new(id.clone()), scope.into());
    let (hover, track) = motion::hover(key("hover"), (HOVER, HOVER), theme::ease_css(), window, cx);
    let on = motion::transition(key("on"), selected, HOVER, theme::ease_css(), window, cx);
    let ink = motion::mix(motion::mix(0.66, 0.9, hover), 1.0, on);
    div()
        .id(id)
        .relative()
        .flex_none()
        .h_full()
        .px(px(TAB_PAD))
        .flex()
        .items_center()
        .gap(px(7.0))
        .cursor_pointer()
        .text_size(px(15.0))
        .line_height(px(20.0))
        .font_weight(WEIGHT_650)
        .text_color(theme::hex_alpha(0xFFFFFF, ink))
        .whitespace_nowrap()
        .on_hover(track)
        .children(bench::probe(format!("season.{}", season.name)))
        .children(
            season
                .playing
                .then(|| div().flex_none().size(px(6.0)).rounded(theme::RADIUS_PILL).bg(fg())),
        )
        .child(SharedString::from(season.name.clone()))
}

/// Le trait sous la saison montrée : sa place et sa largeur, chacune à son ressort. Dans la bande, sans son défilement.
#[derive(Clone, Copy)]
pub struct Rule {
    place: Option<(Sprung, Sprung)>,
    clock: Clock,
}

impl Default for Rule {
    fn default() -> Self {
        Self {
            place: None,
            clock: Clock::new(),
        }
    }
}

impl Rule {
    /// Un pas vers la place de l'élément visé. Rend sa place, sa largeur, et s'il bouge encore.
    pub fn step(&mut self, target: (f32, f32), now: Instant, calm: bool) -> (f32, f32, bool) {
        let dt = self.clock.tick(now);
        let (left, width) = self.place.get_or_insert((Sprung::at(target.0), Sprung::at(target.1)));
        (left.target, width.target) = target;
        if calm || (left.rests(0.2) && width.rests(0.2)) {
            left.land();
            width.land();
        } else {
            left.step(GLIDE, dt);
            width.step(GLIDE, dt);
        }
        let still = left.rests(0.2) && width.rests(0.2);
        (left.value, width.value, !still)
    }
}

/// Le trait sous l'élément `ix` de `handle`, sa bande posée en `width` ; rien tant que sa place n'est pas connue.
pub fn rule(rule: &mut Rule, handle: &ScrollHandle, ix: usize, window: &mut Window) -> Option<Div> {
    let item = handle.bounds_for_item(ix + PROBES)?;
    let band = handle.bounds();
    let start = f32::from(item.origin.x - band.origin.x - handle.offset().x) + TAB_PAD;
    let wide = f32::from(item.size.width) - 2.0 * TAB_PAD;
    let (left, width, moves) = rule.step((start, wide), Instant::now(), device::reduced_motion());
    if moves {
        window.request_animation_frame();
    }
    Some(
        div()
            .absolute()
            .left(px(left) + handle.offset().x)
            .bottom_0()
            .w(px(width))
            .h(px(RULE))
            .rounded(theme::RADIUS_PILL)
            .bg(fg()),
    )
}

/// Le décalage qui CENTRE un élément de la bande, borné à la course (`max` : le défilement possible,
/// positif ; un décalage GPUI est négatif). S'il est déjà entier, loin des bords : `None` (rien à bouger).
/// `item` : son cadre à l'écran, décalage compris.
pub fn centred(
    container: Bounds<Pixels>,
    item: Bounds<Pixels>,
    offset: Point<Pixels>,
    max: Pixels,
) -> Option<Point<Pixels>> {
    let (view, wide) = (container.size.width, item.size.width);
    // La place de l'élément dans le contenu (sans le défilement).
    let start = item.origin.x - container.origin.x - offset.x;
    let scrolled = -offset.x;
    if start >= scrolled + px(EDGE) && start + wide <= scrolled + view - px(EDGE) {
        return None;
    }
    let target = (start - (view - wide) / 2.0).max(px(0.0)).min(max.max(px(0.0)));
    Some(point(-target, offset.y))
}

/// Fait apparaître l'élément `ix` de `handle` (centré) ; `false` tant que sa place n'est pas connue.
pub fn reveal(handle: &ScrollHandle, ix: usize) -> bool {
    let Some(item) = handle.bounds_for_item(ix + PROBES) else {
        return false;
    };
    if let Some(offset) = centred(handle.bounds(), item, handle.offset(), handle.max_offset().x) {
        handle.set_offset(offset);
    }
    true
}

/// Les flèches de bord d'une bande survolée : de quel côté elle déborde encore, et le geste de chacune.
/// `level` : ce qu'on en voit.
pub fn arrows(
    id: (&'static str, &'static str),
    side: f32,
    (scrolled, max): (f32, f32),
    level: f32,
    window: &mut Window,
    cx: &mut App,
    go: impl Fn(bool) -> Click,
) -> Vec<AnyElement> {
    if level <= 0.001 {
        return Vec::new();
    }
    let mut out = Vec::new();
    if scrolled > EPSILON {
        out.push(arrow((id.0, true), side, level, window, cx, go(true)));
    }
    if scrolled < max - EPSILON {
        out.push(arrow((id.1, false), side, level, window, cx, go(false)));
    }
    out
}

pub type Click = Box<dyn Fn(&gpui::ClickEvent, &mut Window, &mut App)>;

/// Une flèche : un rond d'encre, à cheval sur la marge.
fn arrow(
    (id, left): (&'static str, bool),
    size: f32,
    level: f32,
    window: &mut Window,
    cx: &mut App,
    go: Click,
) -> AnyElement {
    let (hover, track) = motion::hover(
        SharedString::from(format!("{id}.hover")),
        (HOVER, HOVER),
        theme::ease_css(),
        window,
        cx,
    );
    let glyph = if left { Icon::CaretLeft } else { Icon::CaretRight };
    let button = div()
        .id(id)
        .relative()
        .size(px(size))
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .bg(motion::mix_rgba(ink(), ink_hover(), hover))
        .cursor_pointer()
        .occlude()
        .children(bench::probe(id))
        .on_hover(track)
        .on_click(move |event, window, cx| {
            cx.stop_propagation();
            go(event, window, cx);
        })
        .child(icon(glyph, px(size * 0.44), fg()));
    let side = div()
        .absolute()
        .top_0()
        .bottom_0()
        .flex()
        .items_center()
        .opacity(level)
        .child(button);
    if left { side.left(px(8.0)) } else { side.right(px(8.0)) }.into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Bounds, size};

    fn rect(x: f32, y: f32, w: f32, h: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(x), px(y)), size(px(w), px(h)))
    }

    #[test]
    fn a_tab_past_the_right_edge_is_centred() {
        // Bande de 400 à x = 100, la saison 5 à 380 px du début du contenu, 90 de large.
        let item = rect(100.0 + 380.0, 0.0, 90.0, 34.0);
        let offset = centred(rect(100.0, 0.0, 400.0, 34.0), item, point(px(0.0), px(0.0)), px(300.0));
        assert_eq!(offset, Some(point(px(-225.0), px(0.0))));
    }

    #[test]
    fn a_visible_tab_does_not_move() {
        let item = rect(100.0 + 120.0, 0.0, 90.0, 34.0);
        assert_eq!(
            centred(rect(100.0, 0.0, 400.0, 34.0), item, point(px(0.0), px(0.0)), px(300.0),),
            None
        );
    }

    #[test]
    fn the_rule_glides_from_a_season_to_the_next_and_stops() {
        let (mut rule, start) = (Rule::default(), Instant::now());
        let at = |ms: u64| start + std::time::Duration::from_millis(ms);
        // Posé d'emblée : il ne traverse pas la bande à l'ouverture.
        assert_eq!(rule.step((300.0, 60.0), at(0), false), (300.0, 60.0, false));
        let mut last = 300.0;
        let mut moves = true;
        for ms in (16..1_200).step_by(16) {
            let (left, _, on) = rule.step((400.0, 72.0), at(ms), false);
            assert!(left >= last - 0.01 && left <= 400.5);
            (last, moves) = (left, on);
        }
        assert!((last - 400.0).abs() < 0.5 && !moves);
        assert_eq!(rule.step((10.0, 40.0), at(1_300), true), (10.0, 40.0, false));
    }
}
