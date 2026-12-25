//! LA FLÈCHE d'une piste qui défile de côté (24/12, Damien : « il considère que je suis sur la carte qui est derrière
//! le bouton ») — la seule de l'app : rangées, bandes d'une fiche, vues d'extension, Octave.
//!
//! - Elle COUVRE ce qu'elle recouvre : sa zone prend toute la hauteur de l'image, au bord. La carte dessous n'en sait
//!   rien : ni survol, ni ouverture, ni aperçu, ni clic, y compris quand une autre arrive sous elle en défilant. La
//!   molette, elle, la traverse.
//! - Au bout de la piste elle s'efface, mais sa zone reste tant que la souris y est : la dernière carte ne s'ouvre pas
//!   sous un clic de trop (`Hot`).
//!
//! ```ignore
//! let look = ArrowLook { fade, more, foot: arrow::CAPTION };
//! arrow::row_arrow("ma-piste.droite", ScrollSide::Right, look, on_click, redraw, window, cx)
//! ```
//! `arrows::with_arrows` pose les deux autour d'une piste et tient leur état : c'est l'appel ordinaire.
use gpui::{
    App, Bounds, ClickEvent, Div, Pixels, Point, ScrollHandle, SharedString, Stateful, Window, canvas, div,
    linear_color_stop, linear_gradient, prelude::*, px, size,
};

use super::scroll::ScrollSide;
use crate::theme;
use crate::{Icon, icon};

/// La largeur de sa zone : la gouttière, et de quoi viser sans regarder. Pas plus : la carte ouverte au bord garde ses
/// boutons.
pub const ZONE: f32 = 56.0;
/// Ce qu'une légende de deux lignes prend sous l'image : la flèche se centre sur l'image.
pub const CAPTION: f32 = 48.0;
const DISC: f32 = 44.0;
/// Visée, elle grandit un peu.
const DISC_HOT: f32 = 48.0;

/// Le côté dont la zone tient la souris ; elle survit à la flèche, au bout de la piste (`hot_at`).
pub type Hot = Option<ScrollSide>;

/// La zone de ce côté existe-t-elle ? La piste continue, ou la souris y est encore. PUR.
pub fn holds(side: ScrollSide, more: bool, hot: Hot) -> bool {
    more || hot == Some(side)
}

/// Le côté dont la zone contient la souris, dans une piste qui occupe `track`. Lu à chaque dessin, jamais retenu : une
/// page qui se refait sous la souris ne l'oublie pas. PUR.
pub fn hot_at(mouse: Point<Pixels>, track: Bounds<Pixels>, foot: f32) -> Hot {
    let image = Bounds::new(track.origin, size(track.size.width, track.size.height - px(foot)));
    hot_in(mouse, image, ZONE)
}

/// Le même, pour une piste dont les images occupent `image` et les zones `zone` points (le rayon des épisodes, dans le
/// lecteur, a les siennes). PUR.
pub fn hot_in(mouse: Point<Pixels>, image: Bounds<Pixels>, zone: f32) -> Hot {
    if !image.contains(&mouse) {
        return None;
    }
    if mouse.x < image.left() + px(zone) {
        Some(ScrollSide::Left)
    } else if mouse.x >= image.right() - px(zone) {
        Some(ScrollSide::Right)
    } else {
        None
    }
}

/// La place de la piste n'est connue qu'APRÈS la mise en page : une rangée qui naît sous une souris arrêtée se dessinait
/// sans flèche, et le clic tombait sur la carte. Posé dans la piste, ce témoin relit la place et la fait se redessiner
/// si le côté dessiné (`drawn`) n'est pas le bon.
pub fn recheck(scroll: ScrollHandle, foot: f32, drawn: Hot, redraw: impl Fn(&mut Window, &mut App) + 'static) -> Div {
    recheck_by(
        move |window| hot_at(window.mouse_position(), scroll.bounds(), foot),
        drawn,
        redraw,
    )
}

/// Le même témoin, quand la piste a ses propres zones : `read` relit le côté tenu.
pub fn recheck_by(
    read: impl Fn(&Window) -> Hot + 'static,
    drawn: Hot,
    redraw: impl Fn(&mut Window, &mut App) + 'static,
) -> Div {
    let look = move |_: Bounds<Pixels>, window: &mut Window, cx: &mut App| {
        if read(window) != drawn {
            window.defer(cx, redraw);
        }
    };
    div().absolute().size_0().child(canvas(look, |_, _, _, _| {}))
}

#[derive(Clone, Copy, Debug)]
pub struct ArrowLook {
    /// L'avancée de son fondu, 0 à 1.
    pub fade: f32,
    /// La piste continue de ce côté.
    pub more: bool,
    /// Ce qui reste sous l'image (la légende).
    pub foot: f32,
}

/// Les deux premiers arrêts du fondu du bord : la page qui recouvre la piste, puis à mi-chemin. Avec le verre, le bord
/// s'allège : un fond plein y laissait une bavure (F-25).
fn fade_stops(glass: bool) -> (f32, f32) {
    if glass { (0.38, 0.14) } else { (0.92, 0.55) }
}

/// `redraw` : la souris vient d'entrer dans la zone ou d'en sortir, sa piste se redessine.
pub fn row_arrow(
    id: impl Into<SharedString>,
    side: ScrollSide,
    look: ArrowLook,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    redraw: impl Fn(&mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let id: SharedString = id.into();
    let p = theme::palette();
    let (level, track) = crate::motion::hover(
        SharedString::from(format!("{id}.hover")),
        (theme::DURATION_HOVER, theme::DURATION_HOVER),
        theme::ease_css(),
        window,
        cx,
    );
    let level = if look.more { level } else { 0.0 };
    let ink = |alpha: f32| gpui::Rgba {
        a: alpha,
        ..p.surface_0
    };
    let (edge, middle) = fade_stops(crate::glass::enabled());
    let left = side == ScrollSide::Left;
    let angle = if left { 90.0 } else { 270.0 };
    // Trois arrêts, donc deux calques.
    let half = |from: f32, to: f32| {
        let half = div().absolute().top_0().bottom_0().w(gpui::relative(0.5));
        let stops = (linear_color_stop(ink(from), 0.0), linear_color_stop(ink(to), 1.0));
        half.bg(linear_gradient(angle, stops.0, stops.1))
    };
    let (near, far) = if left {
        (half(edge, middle).left_0(), half(middle, 0.0).right_0())
    } else {
        (half(edge, middle).right_0(), half(middle, 0.0).left_0())
    };
    // Posé, un disque de la page ; visé, il s'inverse : la couleur la plus vive de la page, son fond pour encre.
    let side_length = DISC + (DISC_HOT - DISC) * level;
    let glyph = if left {
        Icon::CaretLeftBold
    } else {
        Icon::CaretRightBold
    };
    let disc = div()
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .size(px(side_length))
        .rounded(theme::RADIUS_PILL)
        .bg(crate::motion::mix_rgba(p.surface_4, p.text_primary, level))
        .shadow(theme::elev_2())
        .child(icon(
            glyph,
            px(20.0),
            crate::motion::mix_rgba(p.text_primary, p.surface_0, level),
        ));
    let mark = crate::bench::probe(id.clone());
    let zone = div()
        .id(id)
        .absolute()
        .top_0()
        .bottom(px(look.foot))
        .w(px(ZONE))
        .flex()
        .items_center()
        .justify_center()
        .children(mark)
        // Rien dessous ne voit la souris ; la molette continue vers la piste et la page.
        .block_mouse_except_scroll()
        .on_hover(move |hovered, window, cx| {
            track(hovered, window, cx);
            redraw(window, cx);
        })
        .on_click(move |event, window, cx| {
            cx.stop_propagation();
            on_click(event, window, cx);
        })
        .when(look.more, |zone| {
            let picture = div().absolute().inset_0().opacity(look.fade).child(near).child(far);
            let disc = div().relative().opacity(look.fade).child(disc);
            zone.cursor_pointer().child(picture).child(disc)
        });
    if left { zone.left_0() } else { zone.right_0() }
}

#[cfg(test)]
mod tests {
    use gpui::point;

    use super::*;

    #[test]
    fn the_zone_outlives_the_arrow_while_the_mouse_is_on_it() {
        // Dix clics de suite : au dernier, la piste est au bout ; la carte arrivée dessous ne doit rien recevoir.
        assert!(holds(ScrollSide::Right, false, Some(ScrollSide::Right)));
        // La souris partie, plus rien ne couvre la dernière carte.
        assert!(!holds(ScrollSide::Right, false, None));
        assert!(!holds(ScrollSide::Right, false, Some(ScrollSide::Left)));
        assert!(holds(ScrollSide::Left, true, None));
    }

    #[test]
    fn the_side_under_the_mouse_is_read_from_its_place() {
        let track = Bounds::new(point(px(200.0), px(100.0)), size(px(1000.0), px(320.0)));
        let at = |x: f32, y: f32| hot_at(point(px(x), px(y)), track, CAPTION);
        assert_eq!(at(1190.0, 200.0), Some(ScrollSide::Right));
        assert_eq!(at(210.0, 200.0), Some(ScrollSide::Left));
        assert_eq!(at(700.0, 200.0), None);
        // Sur la légende, et la souris sortie de la fenêtre.
        assert_eq!(at(1190.0, 400.0), None);
        assert_eq!(at(-10_000.0, -10_000.0), None);
    }

    #[test]
    fn it_never_covers_the_buttons_of_the_card_open_at_the_edge() {
        // La carte ouverte finit à la gouttière, ses boutons à dix-huit points de son bord.
        assert!(ZONE <= f32::from(super::super::GUTTER_RIGHT) + crate::cards::open::flap::PAD);
    }
}
