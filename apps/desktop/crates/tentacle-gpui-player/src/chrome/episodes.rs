//! Le panneau « ÉPISODES » : le style des autres, 416 de large. L'intertitre, les saisons en puces, puis
//! les épisodes de la saison montrée — la vignette et sa reprise, le numéro, le titre, la
//! durée ; celui qu'on regarde porte la couleur vive du film.

use std::sync::Arc;

use gpui::{
    App, Div, ElementId, InteractiveElement, ParentElement, Pixels, Rgba, SharedString, Stateful,
    StatefulInteractiveElement, Styled, Window, div, px, relative, size,
};
use tentacle_client::{PlaybackEpisodesRow, PlaybackEpisodesSeason};
use tentacle_gpui_kit::images::{ImageBox, Placeholder, image_id};
use tentacle_gpui_kit::theme::{self, WEIGHT_650, WEIGHT_SEMIBOLD, hex, hex_alpha};
use tentacle_gpui_kit::{Icon, bench, icon, motion};

use super::tokens::{HOVER, PANEL_PAD, WEIGHT_550, fg, fg_2, fg_3, ink, on_white, tabular_nums, veil, vivid};

pub const WIDTH: Pixels = px(416.0);
const THUMB: (f32, f32) = (120.0, 67.5);
const THUMB_RADIUS: Pixels = px(9.0);

/// Une saison (`.chip`) : un voile ; affichée, elle s'inverse. Le point dit celle de l'épisode en cours.
pub fn season_chip(season: &PlaybackEpisodesSeason, window: &mut Window, cx: &mut App) -> Stateful<Div> {
    let id = ElementId::Name(format!("player-season-{}", season.id).into());
    let key = |scope: &'static str| ElementId::NamedChild(Arc::new(id.clone()), scope.into());
    let (hover, track) = motion::hover(key("hover"), (HOVER, HOVER), theme::ease_css(), window, cx);
    let on = motion::transition(key("on"), season.selected, HOVER, theme::ease_css(), window, cx);
    let rest = motion::mix_rgba(veil(), hex_alpha(0xFFFFFF, 0.2), hover);
    let dot = if season.selected { on_white() } else { vivid() };
    div()
        .id(id)
        .relative()
        .flex_none()
        .h(px(34.0))
        .px(px(14.0))
        .flex()
        .items_center()
        .gap(px(8.0))
        .rounded(theme::RADIUS_PILL)
        .cursor_pointer()
        .text_size(px(13.5))
        .line_height(px(18.0))
        .font_weight(WEIGHT_SEMIBOLD)
        .bg(motion::mix_rgba(rest, fg(), on))
        .text_color(motion::mix_rgba(fg_2(), on_white(), on))
        .on_hover(track)
        .children(bench::probe(format!("season.{}", season.name)))
        .children(
            season
                .playing
                .then(|| div().flex_none().size(px(7.0)).rounded(theme::RADIUS_PILL).bg(dot)),
        )
        .child(SharedString::from(season.name.clone()))
}

/// La liste des épisodes, suivie par `handle` (l'épisode en cours s'y centre à l'ouverture).
pub fn list(id: &'static str, handle: &gpui::ScrollHandle) -> Stateful<Div> {
    let side = PANEL_PAD - px(8.0);
    div()
        .id(id)
        .min_h_0()
        .flex_1()
        .flex()
        .flex_col()
        .px(side)
        .pb(side)
        .overflow_y_scroll()
        .track_scroll(handle)
}

/// Un message à la place de la liste (aucun épisode, chargement).
pub fn note(text: impl Into<SharedString>) -> Div {
    div()
        .px(px(8.0))
        .py(px(28.0))
        .text_size(px(15.0))
        .line_height(px(22.0))
        .text_color(fg_3())
        .child(text.into())
}

/// La vignette : son image, la marque « déjà vu », la reprise au pied.
fn picture(episode: &PlaybackEpisodesRow) -> Div {
    let shape = size(px(THUMB.0), px(THUMB.1));
    let mut picture = div()
        .relative()
        .flex_none()
        .w(shape.width)
        .h(shape.height)
        .rounded(THUMB_RADIUS)
        .bg(hex(0x232326));
    if episode.image_url.is_some() {
        picture = picture.child(
            ImageBox::new(
                image_id(format!("player-episode-{}", episode.item_id)),
                episode.image_url.clone(),
            )
            .display_size(shape)
            .placeholder(Placeholder::None)
            .rounded(THUMB_RADIUS),
        );
    }
    if let Some(percent) = episode.progress_percent.filter(|percent| *percent > 0.0) {
        let line = |share: f32, alpha: f32| {
            div()
                .absolute()
                .left_0()
                .top_0()
                .bottom_0()
                .w(relative(share))
                .rounded(theme::RADIUS_PILL)
                .bg(hex_alpha(0xFFFFFF, alpha))
        };
        picture = picture.child(
            div()
                .absolute()
                .left(px(8.0))
                .right(px(8.0))
                .bottom(px(8.0))
                .h(px(3.0))
                .child(line(1.0, 0.34))
                .child(line((percent as f32 / 100.0).clamp(0.0, 1.0), 1.0)),
        );
    }
    if episode.watched {
        picture = picture.child(
            div()
                .absolute()
                .top(px(5.0))
                .right(px(5.0))
                .size(px(22.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_PILL)
                .bg(ink())
                .child(icon(Icon::CheckBold, px(12.0), fg())),
        );
    }
    picture
}

/// Une ligne d'épisode.
pub fn episode_row(episode: &PlaybackEpisodesRow, window: &mut Window, cx: &mut App) -> Stateful<Div> {
    let id = ElementId::Name(format!("player-episode-{}", episode.item_id).into());
    let key = ElementId::NamedChild(Arc::new(id.clone()), "hover".into());
    let (level, track) = motion::hover(key, (HOVER, HOVER), theme::ease_css(), window, cx);
    // Celui qu'on regarde garde son voile ; les autres le prennent sous le pointeur.
    let shown = if episode.playing { 1.0 } else { level };
    let line = |size: f32, height: f32| div().truncate().text_size(px(size)).line_height(px(height));
    let words = div()
        .min_w_0()
        .flex_1()
        .flex()
        .flex_col()
        .child(
            line(13.0, 18.0)
                .font_weight(WEIGHT_650)
                .font_features(tabular_nums())
                .text_color(if episode.playing { vivid() } else { fg_3() })
                .child(SharedString::from(episode.code.clone())),
        )
        .child(
            line(15.0, 21.0)
                .font_weight(WEIGHT_550)
                .text_color(fg())
                .child(SharedString::from(episode.title.clone())),
        )
        .children(
            episode
                .runtime
                .clone()
                .map(|runtime| line(13.0, 18.0).text_color(fg_3()).child(SharedString::from(runtime))),
        );
    div()
        .id(id)
        .relative()
        .flex_none()
        .w_full()
        .p(px(8.0))
        .flex()
        .items_center()
        .gap(px(13.0))
        .rounded(px(14.0))
        .cursor_pointer()
        .bg(motion::mix_rgba(Rgba { a: 0.0, ..veil() }, veil(), shown))
        .on_hover(track)
        .children(bench::probe(format!("episode.{}", episode.code)))
        .child(picture(episode))
        .child(words)
}
