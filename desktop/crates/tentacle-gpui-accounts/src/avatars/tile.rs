//! Les tuiles de la galerie (`AvatarTile.tsx`, `UploadTile.tsx`, `avatarGallery.css`) : le rond de
//! 84 du personnage sur le fond imprimé de sa couleur, son nom ; désigné : l'anneau d'accent et la
//! coche. Au survol, le rond se lève de 4 et grandit de 4 % (220 ms), puis bouge selon son
//! tempérament — `float`, `shiver`, `bounce` ; les tempéraments qui TOURNENT (`wiggle`, `sway`,
//! `doze`) restent levés : GPUI ne tourne pas une image.
use std::time::Duration;

use gpui::{
    Animation, AnimationExt, AnyElement, App, ClickEvent, Div, ImageSource, IntoElement, ParentElement, SharedString,
    Styled, Window, div, img, prelude::*, px,
};
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{Icon, bench, icon};

use super::assets::thumb;

/// `TILE_ART`.
pub const ART: f32 = 84.0;

/// Où en est le rond : au repos, ou levé (survol) depuis `flips` bascules.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lifted {
    pub on: bool,
    /// `None` : jamais survolé — posé, sans animation.
    pub flips: Option<usize>,
}

/// Le décalage (x, y) et l'échelle du rond levé à l'instant `t` de la boucle de son tempérament.
fn temperament_at(temperament: &str, t: f32) -> (f32, f32, f32) {
    let wave = |t: f32| 0.5 - 0.5 * (t * std::f32::consts::TAU).cos();
    match temperament {
        // 0 % → −4, 50 % → −10.
        "float" => (0.0, -4.0 - 6.0 * wave(t), 1.04),
        // Quatre poses de 25 % : un frisson de 1,5 autour de la levée, à 6 %.
        "shiver" => match (t * 4.0) as u32 % 4 {
            0 => (0.0, -4.0, 1.06),
            1 => (-1.5, -5.0, 1.06),
            2 => (1.5, -4.0, 1.06),
            _ => (-1.0, -3.0, 1.06),
        },
        // 0 % → −4 ; 35 % → −14 ; 60 % → −2 ; 100 % → −4.
        "bounce" => {
            let y = if t < 0.35 {
                -4.0 - 10.0 * (t / 0.35)
            } else if t < 0.6 {
                -14.0 + 12.0 * ((t - 0.35) / 0.25)
            } else {
                -2.0 - 2.0 * ((t - 0.6) / 0.4)
            };
            (0.0, y, 1.04)
        }
        _ => (0.0, -4.0, 1.04),
    }
}

/// La durée de la boucle d'un tempérament (`--avatar-motion-duration`).
fn temperament_loop(temperament: &str) -> Option<Duration> {
    match temperament {
        "float" => Some(Duration::from_millis(2400)),
        "shiver" => Some(Duration::from_millis(360)),
        "bounce" => Some(Duration::from_millis(800)),
        _ => None,
    }
}

fn place(art: Div, dx: f32, dy: f32, scale: f32) -> Div {
    let grown = ART * (scale - 1.0) / 2.0;
    art.left(px(dx - grown)).top(px(dy - grown)).size(px(ART * scale))
}

/// Le rond, à sa place : au repos, en train de se lever ou de se poser (220 ms, `--ease-out`),
/// puis dans la boucle de son tempérament.
fn lifted_art(art: Div, id: &str, temperament: &'static str, lifted: Lifted) -> AnyElement {
    let art = art.absolute();
    let Some(flips) = lifted.flips else {
        return place(art, 0.0, 0.0, 1.0).into_any_element();
    };
    let (from, to) = if lifted.on { (0.0, 1.0) } else { (1.0, 0.0) };
    let rise = SharedString::from(format!("avatar-rise-{id}-{flips}"));
    if !lifted.on || temperament_loop(temperament).is_none() {
        return art
            .with_animation(
                rise,
                Animation::new(theme::DURATION_BASE).with_easing(theme::ease_out()),
                move |art, t| {
                    let amount = from + (to - from) * t;
                    place(art, 0.0, -4.0 * amount, 1.0 + 0.04 * amount)
                },
            )
            .into_any_element();
    }
    let turn = temperament_loop(temperament).unwrap_or(theme::DURATION_BASE);
    art.with_animation(
        SharedString::from(format!("avatar-loop-{id}-{flips}")),
        Animation::new(turn).repeat().with_easing(theme::ease_in_out()),
        move |art, t| {
            let (dx, dy, scale) = temperament_at(temperament, t);
            place(art, dx, dy, scale)
        },
    )
    .into_any_element()
}

pub struct TileProps {
    pub id: SharedString,
    pub name: SharedString,
    pub tone: gpui::Rgba,
    pub temperament: &'static str,
    pub chosen: bool,
    pub lifted: Lifted,
    pub disabled: bool,
}

/// La tuile d'un personnage.
pub fn avatar_tile(
    props: TileProps,
    on_choose: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_hover: impl Fn(&bool, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let p = theme::palette();
    let face = div()
        .rounded(theme::RADIUS_PILL)
        .overflow_hidden()
        .bg(props.tone)
        .children(thumb(&props.id).map(|image| img(ImageSource::Image(image)).size_full().rounded(theme::RADIUS_PILL)));
    let mut art = div().relative().size(px(ART)).flex_none();
    if props.chosen {
        // `-inset-[5px]` + `0 0 0 3px var(--accent)` : un cadre de 3 à 8 du bord.
        art = art.child(
            div()
                .absolute()
                .left(px(-8.0))
                .top(px(-8.0))
                .size(px(ART + 16.0))
                .rounded(theme::RADIUS_PILL)
                .border_3()
                .border_color(p.accent),
        );
    }
    art = art.child(lifted_art(face, &props.id, props.temperament, props.lifted));
    if props.chosen {
        // La coche : `-bottom-1 -right-1 h-6 w-6 border-2 border-[var(--surface-modal)] bg-accent`.
        art = art.child(
            div()
                .absolute()
                .left(px(ART - 20.0))
                .top(px(ART - 20.0))
                .size(px(24.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_PILL)
                .border_2()
                .border_color(p.surface_modal)
                .bg(p.accent)
                .child(icon(Icon::CheckBold, px(13.0), p.on_accent)),
        );
    }
    div()
        .id(SharedString::from(format!("avatar-tile-{}", props.id)))
        .relative()
        .children(bench::probe(format!("avatars.tile.{}", props.id)))
        .w(px(96.0))
        .pt(px(8.0))
        .pb(px(4.0))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(8.0))
        .rounded(theme::RADIUS_XL)
        .when(!props.disabled, |tile| {
            tile.cursor_pointer().on_click(on_choose).on_hover(on_hover)
        })
        .child(art)
        .child(
            div()
                .max_w_full()
                .truncate()
                .text_size(px(12.0))
                .line_height(px(16.0))
                .font_weight(theme::WEIGHT_MEDIUM)
                .text_color(if props.chosen { p.text_primary } else { p.text_tertiary })
                .child(props.name),
        )
}

/// « Importer une photo » : le rond en pointillés, l'icône d'image, le libellé sur deux lignes.
pub fn upload_tile(
    label: SharedString,
    disabled: bool,
    on_pick: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let p = theme::palette();
    div()
        .id("avatar-tile-upload")
        .relative()
        .children(bench::probe("avatars.tile.upload"))
        .w(px(96.0))
        .pt(px(8.0))
        .pb(px(4.0))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(8.0))
        .rounded(theme::RADIUS_XL)
        .when(!disabled, |tile| tile.cursor_pointer().on_click(on_pick))
        .child(
            div()
                .size(px(ART))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_PILL)
                .border_2()
                .border_dashed()
                .border_color(p.border_strong)
                .bg(p.fill_soft)
                .hover(|style| style.bg(p.fill_medium))
                .child(icon(Icon::ImageSquare, px(28.0), p.text_secondary)),
        )
        .child(
            div()
                .max_w_full()
                .text_center()
                .line_clamp(2)
                .text_size(px(12.0))
                .line_height(px(15.0))
                .font_weight(theme::WEIGHT_MEDIUM)
                .text_color(p.text_tertiary)
                .child(label),
        )
}

#[cfg(test)]
mod tests {
    use super::temperament_at;

    #[test]
    fn a_lifted_portrait_starts_and_ends_its_loop_at_the_lift() {
        for temperament in ["float", "bounce", "wiggle"] {
            let (_, start, _) = temperament_at(temperament, 0.0);
            assert!((start + 4.0).abs() < 1e-3, "{temperament}");
        }
        // Au sommet : dix au-dessus (float), quatorze (bounce).
        assert!((temperament_at("float", 0.5).1 + 10.0).abs() < 1e-3);
        assert!((temperament_at("bounce", 0.35).1 + 14.0).abs() < 1e-3);
    }
}
