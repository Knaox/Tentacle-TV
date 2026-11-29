//! Le panneau « ÉPISODES » (`EpisodeSelectorPanel.tsx`, `.pl-panel--episodes`) : 416 px, haut
//! d'au plus 65 % de la fenêtre ; l'en-tête, les saisons en onglets (`.season-tab`, ton sombre),
//! puis les épisodes de la saison montrée — vignette 16:9, code, titre, durée ; celui qu'on
//! regarde est marqué.

use std::sync::Arc;

use gpui::{
    App, Div, ElementId, InteractiveElement, ParentElement, Pixels, Rgba, SharedString, Stateful,
    StatefulInteractiveElement, Styled, Window, div, px, relative, size,
};
use tentacle_client::{PlaybackEpisodesRow, PlaybackEpisodesSeason};
use tentacle_gpui_kit::glass::GlassSurface;
use tentacle_gpui_kit::images::{ImageBox, Placeholder, image_id};
use tentacle_gpui_kit::theme::{self, WEIGHT_BOLD, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD, hex, hex_alpha};
use tentacle_gpui_kit::wheel::HorizontalTrack;
use tentacle_gpui_kit::{Icon, bench, icon, motion};

use super::panel::panel_bottom;
use super::tokens::INLINE;

/// `.pl-panel--episodes` : `width: 26rem`.
pub const WIDTH: Pixels = px(416.0);

/// Le cadre du panneau : `.ui-menu` sans marge intérieure (`!p-0`), `max-height: 65vh`.
pub fn frame(window_height: Pixels) -> GlassSurface {
    // Sur la vidéo, un verre SOMBRE quel que soit le thème (la référence : `.pl-panel`).
    super::panel::dark_menu()
        .p(px(0.0))
        .absolute()
        .right(INLINE)
        .bottom(panel_bottom())
        .w(WIDTH)
        .max_h(window_height * 0.65)
        .overflow_hidden()
        .occlude()
}

/// Un onglet de saison (`.season-tab`, `[data-tone="dark"]`) : 34 px, 13 px ; choisi : ivoire
/// (#F4F2EE) et encre (#131315), 600 ; sinon l'encre à 0,86 et le texte secondaire, 500. Le point
/// dit la saison de l'épisode en lecture.
/// Les teintes du panneau : verre allumé, celles de `playerGlassPanels.css` (pastilles au noir, la
/// saison affichée à l'accent de marque, encre blanche) ; sinon `[data-tone="dark"]` de
/// `seasonTabs.css` et les remplissages du thème sombre.
struct Tones {
    tab: Rgba,
    tab_hover: Rgba,
    tab_on: Rgba,
    tab_on_fg: Rgba,
    row_hover: Rgba,
    row_current: Rgba,
}

fn tones() -> Tones {
    let p = super::panel::menu_palette();
    if super::panel::glass_on() {
        Tones {
            tab: hex_alpha(0x000000, 0.22),
            tab_hover: hex_alpha(0x000000, 0.3),
            tab_on: theme::palette().brand_dark,
            tab_on_fg: hex(0xFFFFFF),
            row_hover: hex_alpha(0x000000, 0.16),
            row_current: hex_alpha(0x000000, 0.22),
        }
    } else {
        Tones {
            tab: hex_alpha(0x131315, 0.86),
            tab_hover: p.fill_medium,
            tab_on: hex(0xF4F2EE),
            tab_on_fg: hex(0x131315),
            row_hover: p.fill_subtle,
            row_current: p.fill_soft,
        }
    }
}

/// Une couche de l'onglet (`::before`, `::after`) : sous le libellé, à son opacité.
fn tab_layer(color: Rgba, opacity: f32) -> Div {
    div()
        .absolute()
        .inset_0()
        .rounded(theme::RADIUS_PILL)
        .bg(color)
        .opacity(opacity)
}

/// Un onglet de saison. Survol : le voile (`::after`) en fondu de 160 ms (`ease`) ; la saison
/// choisie : sa couche (`::before`) et son encre en fondu, le voile retiré.
pub fn season_tab(season: &PlaybackEpisodesSeason, window: &mut Window, cx: &mut App) -> Stateful<Div> {
    let (p, t) = (super::panel::menu_palette(), tones());
    let id = ElementId::Name(format!("player-season-{}", season.id).into());
    let key = |scope: &'static str| ElementId::NamedChild(Arc::new(id.clone()), scope.into());
    let (hover, track) = motion::hover(
        key("hover"),
        (theme::DURATION_HOVER, theme::DURATION_HOVER),
        theme::ease_css(),
        window,
        cx,
    );
    let on = motion::transition(
        key("on"),
        season.selected,
        theme::DURATION_HOVER,
        theme::ease_css(),
        window,
        cx,
    );
    let mut tab = div()
        .id(id)
        .relative()
        .flex_none()
        .min_h(px(34.0))
        .px(px(14.0))
        .flex()
        .items_center()
        .gap(px(8.0))
        .rounded(theme::RADIUS_PILL)
        .cursor_pointer()
        .text_size(px(13.0))
        .line_height(px(13.0))
        .children(bench::probe(format!("season.{}", season.name)))
        .bg(t.tab)
        .on_hover(track)
        .child(tab_layer(t.tab_hover, hover * (1.0 - on)))
        .child(tab_layer(t.tab_on, on))
        .text_color(motion::mix_rgba(p.text_secondary, t.tab_on_fg, on))
        .font_weight(if season.selected {
            WEIGHT_SEMIBOLD
        } else {
            WEIGHT_MEDIUM
        });
    if season.playing {
        // `.season-tab-dot` : 7 px ; l'encre sur l'onglet choisi, l'accent sinon.
        let dot = if season.selected { t.tab_on_fg } else { p.accent };
        tab = tab.child(div().flex_none().size(px(7.0)).rounded(theme::RADIUS_PILL).bg(dot));
    }
    tab.child(SharedString::from(season.name.clone()))
}

/// La bande des saisons (`px-2 pb-2`, 8 px entre deux onglets) ; elle défile de côté.
pub fn seasons(id: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .flex_none()
        .px(px(8.0))
        .pb(px(8.0))
        .flex()
        .gap(px(8.0))
        .horizontal_track()
}

/// La liste des épisodes : un filet au-dessus (`border-t border-line-subtle`), 6 px de marge.
pub fn list(id: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .min_h_0()
        .flex_1()
        .flex()
        .flex_col()
        .p(px(6.0))
        .border_t_1()
        .border_color(super::panel::separator())
        .overflow_y_scroll()
}

/// Un message au centre de la liste (aucun épisode, chargement).
pub fn note(text: impl Into<SharedString>) -> Div {
    div()
        .px(px(12.0))
        .py(px(32.0))
        .flex()
        .justify_center()
        .text_size(px(14.0))
        .line_height(px(20.0))
        .text_color(super::panel::menu_palette().text_quaternary)
        .child(text.into())
}

/// Une ligne d'épisode : vignette 112 × 63 (rayon 6, la jauge de reprise au pied), code (11 / 700,
/// capitales — à l'accent pour l'épisode en lecture), titre (14 / 500), durée (12 px).
pub fn episode_row(episode: &PlaybackEpisodesRow, window: &mut Window, cx: &mut App) -> Stateful<Div> {
    let p = super::panel::menu_palette();
    let thumb = size(px(112.0), px(63.0));
    let mut picture = div()
        .relative()
        .flex_none()
        .w(thumb.width)
        .h(thumb.height)
        .rounded(px(6.0))
        .bg(p.surface_2);
    if episode.image_url.is_some() {
        picture = picture.child(
            ImageBox::new(
                image_id(format!("player-episode-{}", episode.item_id)),
                episode.image_url.clone(),
            )
            .display_size(thumb)
            .placeholder(Placeholder::None)
            .rounded(px(6.0)),
        );
    }
    if let Some(percent) = episode.progress_percent.filter(|percent| *percent > 0.0) {
        // `inset-x-2 bottom-1.5 h-[3px] bg-[rgba(255,255,255,0.24)]`, la part vue au dégradé de jauge.
        picture = picture.child(
            div()
                .absolute()
                .left(px(8.0))
                .right(px(8.0))
                .bottom(px(6.0))
                .h(px(3.0))
                .rounded(theme::RADIUS_PILL)
                .overflow_hidden()
                .bg(hex_alpha(0xFFFFFF, 0.24))
                .child(
                    div()
                        .h_full()
                        .w(relative((percent as f32 / 100.0).clamp(0.0, 1.0)))
                        .rounded(theme::RADIUS_PILL)
                        .bg(theme::gauge_gradient()),
                ),
        );
    }
    if episode.watched {
        // « Déjà vu » : `right-1 top-1 h-6 px-1.5 rounded-full bg-[rgba(11,11,12,0.72)]`, la coche
        // de 12 px en `#E58CF0` (le marqueur des cartes, couleurs en dur sur l'image).
        picture = picture.child(
            div()
                .absolute()
                .top(px(4.0))
                .right(px(4.0))
                .h(px(24.0))
                .px(px(6.0))
                .flex()
                .items_center()
                .rounded(theme::RADIUS_PILL)
                .bg(hex_alpha(0x0B0B0C, 0.72))
                .child(icon(Icon::CheckCircleFill, px(12.0), hex(0xE58CF0))),
        );
    }
    let mut text = div().min_w_0().flex_1().flex().flex_col().child(
        div()
            .truncate()
            .text_size(px(11.0))
            .line_height(px(16.5))
            .font_weight(WEIGHT_BOLD)
            .text_color(if episode.playing { p.accent } else { p.text_tertiary })
            .child(SharedString::from(episode.code.to_uppercase())),
    );
    text = text.child(
        div()
            .truncate()
            .text_size(px(14.0))
            .line_height(px(20.0))
            .font_weight(WEIGHT_MEDIUM)
            .text_color(p.text_primary)
            .child(SharedString::from(episode.title.clone())),
    );
    if let Some(runtime) = &episode.runtime {
        text = text.child(
            div()
                .mt(px(2.0))
                .text_size(px(12.0))
                .line_height(px(16.0))
                .text_color(p.text_tertiary)
                .child(SharedString::from(runtime.clone())),
        );
    }
    let row_id = ElementId::Name(format!("player-episode-{}", episode.item_id).into());
    let row = div()
        .id(row_id.clone())
        .relative()
        .flex_none()
        .w_full()
        .p(px(8.0))
        .flex()
        .items_center()
        .gap(px(12.0))
        .rounded(theme::RADIUS_MD)
        .cursor_pointer()
        .children(bench::probe(format!("episode.{}", episode.code)))
        .child(picture)
        .child(text);
    // `transition-colors duration-hover` : le fond au survol en 160 ms (courbe de Tailwind) ; celui
    // qu'on regarde garde le sien (`bg-fill-soft`).
    let t = tones();
    if episode.playing {
        return row.bg(t.row_current);
    }
    let key = ElementId::NamedChild(Arc::new(row_id), "hover".into());
    let tailwind = theme::cubic_bezier(0.4, 0.0, 0.2, 1.0);
    let (level, track) = motion::hover(
        key,
        (theme::DURATION_HOVER, theme::DURATION_HOVER),
        tailwind,
        window,
        cx,
    );
    row.bg(motion::mix_rgba(Rgba { a: 0.0, ..t.row_hover }, t.row_hover, level))
        .on_hover(track)
}
