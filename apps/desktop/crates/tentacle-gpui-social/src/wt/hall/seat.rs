//! UN FAUTEUIL (`.seat`) : l'avatar de qui s'y tient, le dossier, son nom, son état. L'anneau de l'avatar dit
//! la lecture : verte, elle joue ; ambre, elle charge ; rouge, elle ne peut pas. Le fauteuil « + » invite.
use gpui::{
    AnyElement, App, Background, ClickEvent, Div, IntoElement, ParentElement, Rgba, SharedString, Styled, Window, div,
    linear_color_stop, linear_gradient, prelude::*, px,
};
use tentacle_client::WtAvatarFace;
use tentacle_gpui_kit::components::{clipped, tip};
use tentacle_gpui_kit::{Icon, bench, icon, t, theme};

use super::super::rows::portrait;
use super::Inks;
use super::seating::SEAT;

pub type Act = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// Ce qu'un fauteuil montre.
pub struct Seated {
    pub id: String,
    pub name: String,
    pub state: String,
    pub face: WtAvatarFace,
    /// L'anneau de la lecture.
    pub ring: Option<Rgba>,
    /// Pas encore là, ou parti : en retrait.
    pub faded: bool,
    /// L'hôte peut libérer la place.
    pub kick: Option<Act>,
}

/// Sous le dossier, jusqu'au bas de la salle.
const FOOT: f32 = 20.0;

/// Les cotes de la maquette, à l'échelle du fauteuil.
struct Cut {
    seat: f32,
    face: f32,
    back: f32,
    overlap: f32,
}

impl Cut {
    fn of(seat: f32) -> Self {
        let k = seat / SEAT;
        Self {
            seat,
            face: (86.0 * k).round(),
            // Le nom et l'état gardent leur corps : le dossier rapetisse moins que le reste.
            back: (116.0 * k).max(92.0).round(),
            overlap: (20.0 * k).round(),
        }
    }
}

/// La hauteur d'un fauteuil de cette largeur, avatar et marge du bas compris.
pub fn height(seat: f32) -> f32 {
    let cut = Cut::of(seat);
    cut.face - cut.overlap + cut.back + FOOT
}

fn shell(cut: &Cut, head: impl IntoElement, back: Div) -> Div {
    div()
        .w(px(cut.seat))
        .flex_none()
        .flex()
        .flex_col()
        .items_center()
        .pb(px(FOOT))
        .child(
            // Le dossier d'abord, l'avatar par-dessus.
            div()
                .relative()
                .w_full()
                .h(px(cut.face - cut.overlap + cut.back))
                .child(back.absolute().bottom_0().left_0().w_full().h(px(cut.back)))
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .left(px((cut.seat - cut.face) / 2.0))
                        .child(head),
                ),
        )
}

fn back(cut: &Cut, name: AnyElement, state: String, inks: &Inks) -> Div {
    div()
        .rounded_t(px(cut.seat * 0.212))
        .rounded_b(px(12.0))
        .pt(px(cut.overlap + 12.0))
        .px(px(6.0))
        .flex()
        .flex_col()
        .items_center()
        .text_center()
        .child(
            div()
                .w_full()
                .text_size(px(14.0))
                .line_height(px(20.0))
                .font_weight(theme::WEIGHT_650)
                .text_color(inks.ink)
                .child(name),
        )
        .child(
            div()
                .w_full()
                .text_size(px(12.5))
                .line_height(px(17.0))
                .line_clamp(2)
                .text_color(inks.ink2)
                .child(state),
        )
}

pub fn seat(who: Seated, width: f32, inks: &Inks) -> AnyElement {
    let cut = Cut::of(width);
    let group = SharedString::from(format!("wt-seat-{}", who.id));
    let name = clipped(SharedString::from(format!("wt-seat-name-{}", who.id)), who.name);
    let head = portrait(&who.face, cut.face, who.ring)
        .when(who.faded, |head| head.child(shade(0.5)))
        .children(bench::probe(format!("wt.seat.{}", who.id)));
    let back = back(&cut, name.into_any_element(), who.state, inks)
        .bg(cloth(inks))
        .when(who.faded, |back| back.opacity(0.6));
    let kick = who.kick.map(|kick| {
        let hover = inks.danger;
        div()
            .id(SharedString::from(format!("wt-kick-{}", who.id)))
            .absolute()
            .top_0()
            .right(px((cut.seat - cut.face) / 2.0 - 8.0))
            .size(px(28.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded(theme::RADIUS_PILL)
            .bg(inks.plate)
            .opacity(0.0)
            .group_hover(group.clone(), |style| style.opacity(1.0))
            .hover(move |style| style.bg(hover))
            .cursor_pointer()
            .tooltip(tip(t!("watchTogether:kick")))
            .child(icon(Icon::X, px(14.0), inks.ink))
            .on_click(kick)
    });
    shell(&cut, head, back)
        .relative()
        .group(group)
        .children(kick)
        .into_any_element()
}

/// Une place libre : le « + », et le geste d'inviter.
pub fn invite(width: f32, inks: &Inks, act: Act) -> AnyElement {
    let cut = Cut::of(width);
    let head = div()
        .size(px(cut.face))
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .bg(inks.free_head)
        .child(icon(Icon::PlusBold, px(cut.face * 0.33), inks.ink));
    let label = t!("watchTogether:invite").into_any_element();
    let back = back(&cut, label, t!("watchTogether:seatFree"), inks).bg(inks.free);
    div()
        .id("wt-seat-invite")
        .children(bench::probe("wt.invite-seat"))
        .opacity(0.8)
        .cursor_pointer()
        .hover(|style| style.opacity(1.0))
        .child(shell(&cut, head, back))
        .on_click(act)
        .into_any_element()
}

/// Quelqu'un qu'on pourrait inviter : son visage attend dans la pénombre, un clic l'invite.
pub fn beckon(id: &str, name: String, face: &WtAvatarFace, width: f32, inks: &Inks, act: Act) -> AnyElement {
    let cut = Cut::of(width);
    let label = clipped(SharedString::from(format!("wt-beckon-name-{id}")), name).into_any_element();
    let group = SharedString::from(format!("wt-beckon-{id}"));
    let lit = |part: Div| part.opacity(0.6).group_hover(group.clone(), |style| style.opacity(1.0));
    let back = lit(back(&cut, label, t!("watchTogether:invite"), inks).bg(inks.free));
    let night = shade(0.45).group_hover(group.clone(), |style| style.opacity(0.0));
    div()
        .id(group.clone())
        .children(bench::probe(format!("wt.beckon.{id}")))
        .group(group.clone())
        .cursor_pointer()
        .child(shell(&cut, portrait(face, cut.face, None).child(night), back))
        .on_click(act)
        .into_any_element()
}

/// La pénombre sur un visage. Un voile, pas une opacité : estompé, un portrait laisserait voir l'initiale dessous.
fn shade(depth: f32) -> Div {
    div()
        .absolute()
        .inset_0()
        .rounded(theme::RADIUS_PILL)
        .bg(theme::hex_alpha(0x000000, depth))
}

/// Un fauteuil vide et éteint : la salle quand personne n'y est.
pub fn empty(width: f32, inks: &Inks) -> AnyElement {
    let cut = Cut::of(width);
    let back = div()
        .rounded_t(px(cut.seat * 0.212))
        .rounded_b(px(12.0))
        .bg(cloth(inks));
    shell(&cut, div(), back).opacity(0.7).into_any_element()
}

/// L'étoffe d'un dossier : la couleur de la salle, éclairée d'en haut.
fn cloth(inks: &Inks) -> Background {
    linear_gradient(
        0.0,
        linear_color_stop(inks.seat_low, 0.0),
        linear_color_stop(inks.seat_high, 1.0),
    )
}
