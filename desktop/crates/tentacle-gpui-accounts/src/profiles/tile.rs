//! `ProfileTile.tsx` : une tuile de « Qui regarde ? » — le rond (132), l'anneau du focus clavier,
//! celui du profil en cours, le cadenas, le nom et sa légende. Le survol et le focus grandissent
//! le rond de 3 % SUR PLACE (220 ms, `--ease-out`) : GPUI n'a pas d'échelle d'élément, chaque
//! pièce du rond prend donc sa taille et sa place à l'échelle.
use gpui::{
    Animation, AnimationExt, AnyElement, App, ClickEvent, Div, IntoElement, ParentElement, SharedString, Styled,
    Window, div, prelude::*, px,
};
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{Icon, bench, icon};

use super::avatar::family_avatar;
use super::model::Tile;

/// `TILE_AVATAR`.
pub const AVATAR: f32 = 132.0;
/// `group-hover:scale-[1.03]`.
pub const LIFTED: f32 = 1.03;

/// L'échelle du rond : d'où elle part, où elle va ; `flips` change à chaque bascule (l'animation
/// rejoue) — `None` : posée, sans animation (l'arrivée de l'écran).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lift {
    pub from: f32,
    pub to: f32,
    pub flips: Option<usize>,
}

pub struct TileProps<'a> {
    pub tile: &'a Tile,
    pub index: usize,
    /// Le focus du clavier est sur cette tuile (son anneau).
    pub focused: bool,
    pub lift: Lift,
    /// Un autre profil s'ouvre : celle-ci s'efface.
    pub receding: bool,
    /// Elle s'ouvre : elle voyage de tant de points vers le centre de la rangée (260 ms).
    pub travel: Option<f32>,
    /// Sa séance tarde à s'ouvrir (150 ms passées) : le petit anneau de chargement (F-9).
    pub opening: bool,
    pub disabled: bool,
}

/// Une pièce du rond, à `left` du coin et de `side` de côté AU REPOS, mise à l'échelle autour du
/// centre du rond.
fn placed(piece: Div, left: f32, side: f32, lift: Lift, id: SharedString) -> AnyElement {
    let half = AVATAR / 2.0;
    let at = move |piece: Div, scale: f32| {
        let offset = half - (half - left) * scale;
        piece.left(px(offset)).top(px(offset)).size(px(side * scale))
    };
    let piece = piece.absolute();
    match lift.flips {
        None => at(piece, lift.to).into_any_element(),
        Some(flips) => piece
            .with_animation(
                SharedString::from(format!("{id}-{flips}")),
                Animation::new(theme::DURATION_CARD).with_easing(theme::ease_out()),
                move |piece, t| at(piece, lift.from + (lift.to - lift.from) * t),
            )
            .into_any_element(),
    }
}

pub fn profile_tile(
    props: TileProps<'_>,
    on_pick: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    on_hover: impl Fn(&bool, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let p = theme::palette();
    let TileProps {
        tile,
        index,
        focused,
        lift,
        receding,
        travel,
        opening,
        disabled,
    } = props;
    let piece_id = |name: &str| SharedString::from(format!("profile-tile-{index}-{name}"));
    let mut round = div().relative().size(px(AVATAR)).flex_none();
    if focused && !disabled {
        // L'anneau du focus : `-inset-1.5 ring-2 ring-line-focus`.
        let ring = div()
            .rounded(theme::RADIUS_PILL)
            .border_2()
            .border_color(p.border_focus);
        round = round.child(placed(ring, -8.0, AVATAR + 16.0, lift, piece_id("focus")));
    }
    if tile.current {
        // Le profil en cours : `-inset-1 ring-2 ring-content-primary`.
        let ring = div()
            .rounded(theme::RADIUS_PILL)
            .border_2()
            .border_color(p.text_primary);
        round = round.child(placed(ring, -6.0, AVATAR + 12.0, lift, piece_id("current")));
    }
    let face = div()
        .when(tile.locked, |face| face.opacity(0.8))
        // Déconnecté de l'appareil : grisé (la photo perd ses couleurs dans `family_avatar`).
        .when(tile.signed_out, |face| face.opacity(0.55))
        .child(family_avatar(tile, px(AVATAR * lift.to), "tile").size_full());
    round = round.child(placed(face, 0.0, AVATAR, lift, piece_id("face")));
    if tile.needs_pin && !opening {
        // Le cadenas : `bottom-1 right-1 h-8 w-8 bg-surface-3 shadow-edge`.
        let badge = div()
            .flex()
            .items_center()
            .justify_center()
            .rounded(theme::RADIUS_PILL)
            .bg(p.surface_3)
            .shadow(crate::paint::css_shadow(theme::shadows().shadow_edge))
            .child(icon(Icon::LockBold, px(15.0), p.text_primary));
        round = round.child(placed(badge, AVATAR - 36.0, 32.0, lift, piece_id("lock")));
    }
    if opening {
        // L'anneau de chargement, à la place du cadenas (une tuile qui s'ouvre n'en montre plus).
        let badge = super::opening::ring_badge(piece_id("ring-turn"));
        round = round.child(placed(badge, AVATAR - 36.0, 32.0, lift, piece_id("ring")));
    }
    let caption_color = if tile.locked {
        p.status_error_fg
    } else if tile.current {
        p.text_secondary
    } else {
        p.text_tertiary
    };
    let lit = focused || lift.to > 1.0;
    let tile_box = div()
        .id(("profile-tile", index))
        .relative()
        .children(bench::probe(format!("profiles.tile.{index}")))
        .w(px(152.0))
        .p(px(8.0))
        .flex()
        .flex_none()
        .flex_col()
        .items_center()
        .gap(px(12.0))
        .rounded(theme::RADIUS_XL)
        .when(!disabled, |tile| {
            tile.cursor_pointer().on_click(on_pick).on_hover(on_hover)
        })
        .child(round)
        .child(
            div()
                .w_full()
                .flex()
                .flex_col()
                .items_center()
                .child(
                    div()
                        .w_full()
                        .truncate()
                        .text_center()
                        .text_size(px(16.0))
                        .line_height(px(24.0))
                        .font_weight(theme::WEIGHT_SEMIBOLD)
                        .text_color(if tile.signed_out {
                            p.text_tertiary
                        } else if lit && !disabled {
                            p.text_primary
                        } else {
                            p.text_secondary
                        })
                        .child(tile.name.clone()),
                )
                .child(
                    div()
                        .mt(px(2.0))
                        .h(px(16.0))
                        .text_size(px(12.0))
                        .line_height(px(16.0))
                        .when(tile.current && !tile.locked, |caption| {
                            caption.font_weight(theme::WEIGHT_MEDIUM)
                        })
                        .text_color(caption_color)
                        .children(tile.caption.clone()),
                ),
        );
    // `ProfileTile.tsx` : la tuile choisie voyage vers le centre (260 ms, `--ease-out`) ; les autres
    // s'effacent (200 ms).
    if let Some(shift) = travel {
        return tile_box
            .with_animation(
                ("profile-tile-travel", index),
                Animation::new(std::time::Duration::from_millis(260)).with_easing(theme::ease_out()),
                move |tile, t| tile.left(px(shift * t)),
            )
            .into_any_element();
    }
    if receding {
        return tile_box
            .with_animation(
                ("profile-tile-recede", index),
                Animation::new(std::time::Duration::from_millis(200)).with_easing(theme::ease_out()),
                |tile, t| tile.opacity(1.0 - t),
            )
            .into_any_element();
    }
    tile_box.into_any_element()
}
