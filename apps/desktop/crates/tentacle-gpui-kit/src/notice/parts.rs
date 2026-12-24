//! LES PIÈCES d'un avis : ses encres, sa plaque, son signe dans un disque, ses boutons, sa croix.
use gpui::{AnyElement, App, Div, ElementId, Rgba, SharedString, Window, div, prelude::*, px};

use super::ring::ring;
use super::{Click, Notice, Stage, Weight};
use crate::components::{Button, ButtonSize, ButtonVariant, Floats as _, spinner, tip};
use crate::glass::{self, GlassSpec, GlassSurface};
use crate::paint::frost::{self, Grade};
use crate::theme::{self, hex, hex_alpha};
use crate::{Icon, bench, i18n, icon};

const DISC: f32 = 38.0;

/// Le graphite d'un avis posé sur la vidéo. Plein, sans verre : une rangée est trop mince pour lui (AppKit y change de
/// matière, `glass::surface`), et du blanc doit s'y lire sur un film blanc.
const FILM: Rgba = hex_alpha(0x141416, 0.92);

/// Les encres de ce qu'on écrit.
pub(super) struct Inks {
    pub text: Rgba,
    pub soft: Rgba,
    pub hover: Rgba,
    /// Le signe, et son disque.
    pub sign: Rgba,
    pub disc: Rgba,
}

pub(super) fn inks(weight: Weight, stage: Stage) -> Inks {
    let p = theme::palette();
    let film = stage == Stage::Film;
    let (sign, disc) = match weight {
        Weight::Blocking | Weight::Failed => (p.status_error_fg, p.status_error_bg),
        Weight::Warning => (p.status_warning_fg, p.status_warning_bg),
        Weight::Done => (p.status_success_fg, p.status_success_bg),
        Weight::Info | Weight::Brief if film => (hex(0xFFFFFF), hex_alpha(0xFFFFFF, 0.12)),
        Weight::Info | Weight::Brief => (p.accent, Rgba { a: 0.16, ..p.accent }),
    };
    let (text, soft, hover) = if film {
        (hex(0xFFFFFF), hex_alpha(0xFFFFFF, 0.8), hex_alpha(0xFFFFFF, 0.12))
    } else {
        (p.text_primary, p.text_secondary, p.fill_soft)
    };
    Inks {
        text,
        soft,
        hover,
        sign,
        disc,
    }
}

/// La plaque : la matière des menus sur une page, le graphite des panneaux sur un film.
pub(super) fn plate(id: SharedString, radius: f32, stage: Stage) -> GlassSurface {
    let spec = GlassSpec::surface().radius(radius);
    let surface = match stage {
        Stage::Page => glass::surface(id, spec).plate(px(radius), Grade::Deep),
        Stage::Film => glass::surface(id, spec.off())
            .rounded(px(radius))
            .bg(FILM)
            .habit_child(frost::rim(px(radius))),
    };
    surface.floats().relative().shadow(theme::shadow_dropdown())
}

/// Le signe dans son disque ; l'anneau du temps qui reste autour. Survolé, le temps s'arrête : le signe le dit.
pub(super) fn sign(notice: &Notice, inks: &Inks) -> Div {
    let held = notice.countdown.is_some_and(|countdown| !countdown.running);
    let glyph = if notice.busy {
        spinner(SharedString::from(format!("{}-busy", notice.key)), px(18.0), inks.sign).into_any_element()
    } else {
        let glyph = if held { Icon::PauseFill } else { notice.glyph };
        icon(glyph, px(if held { 13.0 } else { 18.0 }), inks.sign).into_any_element()
    };
    let inset = if notice.countdown.is_some() { 4.0 } else { 0.0 };
    div()
        .relative()
        .size(px(DISC))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .child(
            div()
                .absolute()
                .inset(px(inset))
                .rounded(theme::RADIUS_PILL)
                .bg(inks.disc),
        )
        .children(notice.countdown.map(|countdown| ring(countdown.remaining, inks.sign)))
        .child(div().relative().child(glyph))
}

pub(super) fn button(key: &str, name: &str, label: SharedString, click: Click, stage: Stage, main: bool) -> Button {
    let variant = match (stage, main) {
        (Stage::Film, true) => ButtonVariant::White,
        (Stage::Film, false) => ButtonVariant::Grey,
        (Stage::Page, true) => ButtonVariant::Solid,
        (Stage::Page, false) => ButtonVariant::Soft,
    };
    Button::new(SharedString::from(format!("notice.{key}.{name}")), label)
        .variant(variant)
        .size(ButtonSize::Small)
        .on_click(move |_, window, cx| click(window, cx))
}

pub(super) fn cross(key: &str, click: Click, inks: &Inks) -> AnyElement {
    let hover = inks.hover;
    let name = SharedString::from(format!("notice.{key}.close"));
    div()
        .id(name.clone())
        .relative()
        .children(bench::probe(name))
        .size(px(32.0))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .cursor_pointer()
        .hover(move |style| style.bg(hover))
        .active(move |style| style.opacity(0.7))
        .tooltip(tip(i18n::tr("notices:close")))
        .child(icon(Icon::XBold, px(13.0), inks.soft))
        .on_click(move |_, window, cx| click(window, cx))
        .into_any_element()
}

/// Un geste discret, souligné : « Ne plus afficher », « Nouveautés ».
pub fn quiet_link(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let p = theme::palette();
    div()
        .id(id)
        .py(px(4.0))
        .text_size(px(13.0))
        .line_height(px(18.0))
        .text_color(p.text_tertiary)
        .underline()
        .cursor_pointer()
        .hover(move |style| style.text_color(p.text_primary))
        .child(label.into())
        .on_click(move |_, window, cx| on_click(window, cx))
}
