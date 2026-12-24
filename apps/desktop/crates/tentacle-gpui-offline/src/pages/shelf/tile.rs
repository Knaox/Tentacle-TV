//! UNE AFFICHE de ce qui est là : un clic dessus ouvre la fiche (une série déplie ses épisodes), le rond « lire »
//! regarde tout de suite ; au survol, la corbeille. En sélection, le clic coche.
use gpui::{AnyElement, App, ClickEvent, Div, SharedString, Stateful, Window, div, prelude::*, px, size};
use tentacle_gpui_kit::cards::frame::{self, FrameSpec, card_frame};
use tentacle_gpui_kit::components::{ButtonSize, ButtonVariant, IconButton, clipped};
use tentacle_gpui_kit::images::{ImageBox, Placeholder, image_id};
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, bench, i18n, icon};

use crate::pages::parts::gauge;

pub type Click = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// L'état coché d'une affiche en sélection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Picked {
    None,
    Some,
    All,
}

pub struct Tile {
    pub key: SharedString,
    pub image: Option<String>,
    pub title: String,
    pub said: String,
    /// La part vue d'un titre entamé.
    pub seen: Option<f32>,
    pub watched: bool,
    /// Ses épisodes sont dépliés dessous.
    pub open: bool,
    /// En sélection.
    pub picked: Option<Picked>,
    pub halo: Option<AnyElement>,
}

pub struct Acts {
    pub open: Click,
    pub play: Option<Click>,
    pub remove: Click,
}

/// La case d'une affiche : vide, pleine, ou un trait quand une partie seulement est cochée.
fn check(picked: Picked) -> Div {
    let p = theme::palette();
    let white = theme::hex_alpha(0xFFFFFF, 1.0);
    let on = picked != Picked::None;
    div()
        .absolute()
        .top(px(10.0))
        .left(px(10.0))
        .flex()
        .items_center()
        .justify_center()
        .size(px(24.0))
        .rounded(theme::RADIUS_PILL)
        .border_2()
        .border_color(if on { p.accent } else { white })
        .bg(if on { p.accent } else { theme::hex_alpha(0x000000, 0.55) })
        .children(match picked {
            Picked::All => Some(icon(Icon::CheckBold, px(13.0), p.on_accent).into_any_element()),
            Picked::Some => Some(
                div()
                    .w(px(10.0))
                    .h(px(2.5))
                    .rounded(px(2.0))
                    .bg(p.on_accent)
                    .into_any_element(),
            ),
            Picked::None => None,
        })
}

/// « Vu », en haut à droite.
fn watched_mark() -> Div {
    div()
        .absolute()
        .top(px(10.0))
        .right(px(10.0))
        .size(px(24.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .bg(theme::hex_alpha(0x000000, 0.62))
        .child(icon(Icon::CheckBold, px(13.0), theme::hex_alpha(0xFFFFFF, 1.0)))
}

fn fallback(title: &str) -> impl IntoElement {
    let p = theme::palette();
    // Aux coins du cadre : GPUI ne rogne qu'en rectangle.
    frame::clip()
        .fill()
        .flex()
        .items_center()
        .justify_center()
        .px(px(12.0))
        .bg(p.surface_2)
        .text_color(p.text_tertiary)
        .text_size(px(14.0))
        .text_center()
        .child(title.to_owned())
}

pub fn tile(
    tile: Tile,
    width: f32,
    hovered: bool,
    on_hover: impl Fn(bool, &mut Window, &mut App) + 'static,
    acts: Acts,
) -> Stateful<Div> {
    let p = theme::palette();
    let height = (width * 1.5).round();
    let shape = size(px(width), px(height));
    let selecting = tile.picked.is_some();
    let mut layers: Vec<AnyElement> = vec![match tile.image {
        Some(url) => ImageBox::new(image_id(format!("offline-poster-{}", tile.key)), Some(url))
            .display_size(shape)
            .placeholder(Placeholder::Skeleton)
            .rounded(theme::RADIUS_LG)
            .into_any_element(),
        None => fallback(&tile.title).into_any_element(),
    }];
    if tile.watched {
        layers.push(watched_mark().into_any_element());
    }
    if let Some(picked) = tile.picked {
        layers.push(check(picked).into_any_element());
    }
    if let Some(seen) = tile.seen {
        let bar = gauge(seen, 4.0, p.accent);
        layers.push(
            div()
                .absolute()
                .left(px(12.0))
                .right(px(12.0))
                .bottom(px(10.0))
                .child(bar)
                .into_any_element(),
        );
    }
    if !selecting {
        let lift = if tile.seen.is_some() { 24.0 } else { 10.0 };
        let act = |name: &str, glyph: Icon, label: &str, click: Click| {
            IconButton::new(SharedString::from(format!("{}.{name}", tile.key)), glyph)
                .size(ButtonSize::Medium)
                .variant(ButtonVariant::OnMedia)
                .title(i18n::tr(label))
                .on_click(move |event, window, cx| {
                    cx.stop_propagation();
                    click(event, window, cx);
                })
        };
        if hovered {
            let remove = act("remove", Icon::Trash, "downloads:delete", acts.remove);
            layers.push(
                div()
                    .absolute()
                    .left(px(10.0))
                    .bottom(px(lift))
                    .child(remove)
                    .into_any_element(),
            );
        }
        if let Some(play) = acts.play {
            let play = act("play", Icon::PlayFill, "mueDownloads:watch", play);
            layers.push(
                div()
                    .absolute()
                    .right(px(10.0))
                    .bottom(px(lift))
                    .child(play)
                    .into_any_element(),
            );
        }
    }
    let marked = tile.open || tile.picked.is_some_and(|picked| picked != Picked::None);
    let frame = card_frame(
        FrameSpec {
            size: shape,
            hover: if hovered && !selecting { 1.0 } else { 0.0 },
            rises: false,
            opacity: 1.0,
        },
        layers,
    );
    div()
        .id(tile.key.clone())
        .w(px(width))
        .flex_none()
        .flex()
        .flex_col()
        .cursor_pointer()
        .on_hover(move |hovered, window, cx| on_hover(*hovered, window, cx))
        .on_click(acts.open)
        // `card_frame` est posé en ABSOLU : sa boîte de repos tient la place de l'image.
        .child(
            div()
                .relative()
                .children(bench::probe(tile.key.clone()))
                .w(px(width))
                .h(px(height))
                .flex_none()
                .child(frame)
                .when(marked, |frame| {
                    frame.child(
                        div()
                            .absolute()
                            .inset(px(-3.0))
                            .rounded(theme::RADIUS_LG + px(3.0))
                            .border_2()
                            .border_color(p.accent),
                    )
                })
                .children(tile.halo),
        )
        .child(
            // Coupé, il se lit entier au survol.
            clipped(SharedString::from(format!("{}.name", tile.key)), tile.title)
                .mt(px(11.0))
                .text_size(px(14.0))
                .line_height(px(20.0))
                .font_weight(WEIGHT_SEMIBOLD)
                .text_color(p.text_primary),
        )
        .child(
            div()
                .truncate()
                .text_size(px(13.0))
                .line_height(px(19.0))
                .text_color(p.text_tertiary)
                .child(tile.said),
        )
}
