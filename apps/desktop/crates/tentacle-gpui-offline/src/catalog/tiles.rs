//! Les TUILES du catalogue de l'appareil — `OfflinePosterCard` (affiche 2:3 : film, série) et
//! `OfflineEpisodeCard` (vignette 16:9 : « Reprendre », « Épisode suivant »), images lues sur le
//! disque (`LocalCardImage`). Le cadre est celui du catalogue (`cards::frame`) : 3 % de plus au
//! survol, l'ombre qui monte. ÉCART : ni le plateau du survol (« Lire », « Vu ») ni la note.
use gpui::{AnyElement, App, ClickEvent, Div, SharedString, Stateful, Window, div, prelude::*, px, size};
use tentacle_gpui_kit::cards::frame::{self, FrameSpec, card_frame};
use tentacle_gpui_kit::images::{ImageBox, Placeholder, image_id};
use tentacle_gpui_kit::theme;

type Click = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// Une tuile : son image (ou son titre en repli), sa légende, son survol.
pub struct Tile {
    pub key: SharedString,
    pub image: Option<String>,
    pub title: String,
    pub subtitle: Option<String>,
    pub progress: Option<f32>,
    pub watched: bool,
}

fn fallback(title: &str) -> Div {
    let p = theme::palette();
    // Aux coins du cadre (`frame::clip`) : GPUI ne rogne qu'en rectangle.
    frame::clip()
        .fill()
        .flex()
        .items_center()
        .justify_center()
        .px(px(12.0))
        .bg(p.surface_2)
        .text_color(p.text_tertiary)
        .text_size(px(13.0))
        .text_center()
        .child(title.to_owned())
}

/// La barre de progression commune (bas de l'image, `--accent`).
fn progress_bar(ratio: f32) -> Div {
    let p = theme::palette();
    div()
        .absolute()
        .left(px(10.0))
        .right(px(10.0))
        .bottom(px(10.0))
        .h(px(4.0))
        .rounded(theme::RADIUS_PILL)
        .bg(p.fill_strong)
        .child(
            div()
                .h_full()
                .w(gpui::relative(ratio))
                .rounded(theme::RADIUS_PILL)
                .bg(p.accent),
        )
}

/// La coche « vu » en haut à droite (`CardStatusMarkers`).
fn watched_mark() -> Div {
    let p = theme::palette();
    div()
        .absolute()
        .top(px(8.0))
        .right(px(8.0))
        .size(px(22.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .bg(p.surface_overlay)
        .child(tentacle_gpui_kit::icons::icon(
            tentacle_gpui_kit::Icon::Check,
            px(13.0),
            p.text_primary,
        ))
}

/// Une tuile de largeur `width`, au rapport `ratio` (hauteur / largeur), survolée ou non.
pub fn tile(
    tile: Tile,
    width: f32,
    ratio: f32,
    hovered: bool,
    on_hover: impl Fn(bool, &mut Window, &mut App) + 'static,
    on_click: Click,
) -> Stateful<Div> {
    let p = theme::palette();
    let height = width * ratio;
    let image: AnyElement = match tile.image {
        Some(url) => ImageBox::new(image_id(format!("offline-art-{}", tile.key)), Some(url))
            .display_size(size(px(width), px(height)))
            .placeholder(Placeholder::Skeleton)
            .rounded(theme::RADIUS_LG)
            .into_any_element(),
        None => fallback(&tile.title).into_any_element(),
    };
    let mut layers = vec![image];
    if let Some(ratio) = tile.progress {
        layers.push(progress_bar(ratio).into_any_element());
    }
    if tile.watched {
        layers.push(watched_mark().into_any_element());
    }
    let frame = card_frame(
        FrameSpec {
            size: size(px(width), px(height)),
            hover: if hovered { 1.0 } else { 0.0 },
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
        .gap(px(8.0))
        .cursor_pointer()
        .on_hover(move |hovered, window, cx| on_hover(*hovered, window, cx))
        .on_click(on_click)
        // `card_frame` est posé en ABSOLU : sa boîte de repos tient la place de l'image.
        .child(div().relative().w(px(width)).h(px(height)).flex_none().child(frame))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .min_w_0()
                .child(
                    div()
                        .text_size(px(14.0))
                        .font_weight(theme::WEIGHT_SEMIBOLD)
                        .text_color(if hovered { p.text_primary } else { p.text_secondary })
                        .truncate()
                        .child(tile.title),
                )
                .children(tile.subtitle.map(|subtitle| {
                    div()
                        .text_size(px(12.0))
                        .text_color(p.text_tertiary)
                        .truncate()
                        .child(subtitle)
                })),
        )
}
