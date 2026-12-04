//! SAISONS ET ÉPISODES — `EpisodeList.tsx`, `episodes/SeasonTabs.tsx`, `theme/seasonTabs.css` : la
//! bande des saisons (une pastille par saison : la saison affichée PLEINE et neutre, celle qu'on
//! regarde marquée d'un point, une saison vue de la coche, chacune son nombre d'épisodes), puis la
//! liste des épisodes de la saison ouverte. Sur une série comme sur un épisode (sa série).
use gpui::{Context, Div, SharedString, Stateful, div, prelude::*, px};
use tentacle_client::{FicheCard, FicheView};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant};
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::wheel::HorizontalTrack;
use tentacle_gpui_kit::{Icon, bench, i18n, icon, t};

use super::MediaPage;
use super::seasons_state::series_of;
use super::{episode_list, strip};
use crate::text::{Face, tracked};

/// Une pastille de saison (`.season-tab`).
fn season_tab(
    season: &FicheCard,
    (selected, marked, aimed): (bool, bool, bool),
    cx: &mut Context<MediaPage>,
) -> Stateful<Div> {
    let p = theme::palette();
    let id = SharedString::from(format!("detail.season.{}", season.id));
    let count = season.episode_count.map(|count| count as u32);
    let watched = !marked && season.watched && count != Some(0);
    // Sur la pastille pleine, tout prend son encre (`--season-tab-on-fg`).
    let ink = if selected { p.cta_primary_fg } else { p.text_primary };
    let quiet = if selected { p.cta_primary_fg } else { p.text_secondary };
    let season_id = season.id.clone();
    div()
        .id(id.clone())
        .relative()
        .children(bench::probe(id))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(8.0))
        .h(px(40.0))
        .px(px(16.0))
        .rounded(theme::RADIUS_PILL)
        .text_size(px(14.0))
        .line_height(px(14.0))
        .font_weight(if selected {
            theme::WEIGHT_SEMIBOLD
        } else {
            theme::WEIGHT_MEDIUM
        })
        .text_color(ink)
        .whitespace_nowrap()
        .cursor_pointer()
        .map(|tab| {
            if selected {
                tab.bg(p.cta_primary_bg)
            } else {
                // `--glass-tint-strong`, son liseré (`--season-tab-border` : `--border-subtle` en clair
                // seulement), et le voile de survol (`--fill-medium`).
                tab.bg(p.glass_tint_strong)
                    .when(theme::mode() == theme::ThemeMode::Light, |tab| {
                        tab.border_1().border_color(theme::hex_alpha(0x131315, 0.09))
                    })
                    .hover(|style| style.bg(p.fill_medium))
            }
        })
        .active(|style| {
            let pressed = 40.0 * theme::PRESS_SCALE;
            style.h(px(pressed)).my(px((40.0 - pressed) / 2.0))
        })
        // Visée au clavier : l'anneau de focus (`--border-focus`), la pastille ne bouge pas.
        .when(aimed, |tab| tab.border_2().border_color(p.border_focus))
        .when(marked, |tab| {
            // Le point « en cours » : la teinte franche (`--season-tab-dot`).
            tab.child(
                div()
                    .size(px(7.0))
                    .flex_none()
                    .rounded(theme::RADIUS_PILL)
                    .bg(if selected { p.cta_primary_fg } else { p.accent }),
            )
        })
        .when(watched, |tab| tab.child(icon(Icon::CheckCircleFill, px(15.0), quiet)))
        .child(season.name.clone())
        .children(count.filter(|count| *count > 0).map(|count| {
            // `.season-tab-count`.
            div()
                .min_w(px(24.0))
                .px(px(6.0))
                .py(px(3.0))
                .flex()
                .justify_center()
                .rounded(theme::RADIUS_PILL)
                .bg(if selected {
                    theme::hex_alpha(0x7F7F7F, 0.22)
                } else {
                    p.fill_soft
                })
                .text_size(px(12.0))
                .line_height(px(12.0))
                .font_weight(theme::WEIGHT_SEMIBOLD)
                .text_color(quiet)
                .child(count.to_string())
        }))
        .on_click(cx.listener(move |page, _, _, cx| page.pick_season(season_id.clone(), cx)))
}

/// « Télécharger la saison » (`SeasonDownloadAction`, `btn btn-soft btn-sm`) : la feuille du hors ligne
/// en mode saison, ouverte par son action nommée (aucune dépendance entre zones).
fn keep_season(
    page: &MediaPage,
    view: &FicheView,
    season: Option<&FicheCard>,
    cx: &mut Context<MediaPage>,
) -> Option<Button> {
    let season = season.filter(|season| season.episode_count.unwrap_or(0.0) > 0.0)?;
    // D-34 : une séance de profil ne voit rien du hors ligne.
    if !page.offline_shown(cx) {
        return None;
    }
    let series = view.series_name.clone().unwrap_or_else(|| view.name.clone());
    // `subjectOf` : « Série · Saison 2 » ; sans numéro, le nom de la saison.
    // La carte d'une saison n'a pas toujours son numéro : celui qui termine son nom (« Season 1 »).
    let number = season
        .index_number
        .or_else(|| season.name.rsplit(' ').next().and_then(|last| last.parse::<f64>().ok()));
    let season_label = match number {
        Some(number) => t!("downloads:seasonLabel", num = number),
        None => season.name.clone(),
    };
    let subject = format!("{series} · {season_label}");
    let series_id = view.series_id.clone().unwrap_or_else(|| view.id.clone());
    let data = serde_json::json!({ "item_id": season.id, "title": subject, "season": true, "series_id": series_id });
    // K-3 : toute la saison est déjà sur l'appareil (ou en route) — le bouton le dit et ne regarde rien.
    let taken = page.season_taken(cx);
    let label = i18n::tr(taken.unwrap_or("downloads:seasonDownload"));
    Some(
        Button::new("detail.season-keep", label)
            .variant(ButtonVariant::Soft)
            .size(ButtonSize::Small)
            .icon(taken.map_or(Icon::DownloadSimple, |_| Icon::DownloadSimpleFill))
            .disabled(taken.is_some())
            .on_click(move |_, _, cx| {
                if let Ok(action) = cx.build_action("offline::KeepOffline", Some(data.clone())) {
                    cx.defer(move |cx| cx.dispatch_action(action.as_ref()));
                }
            }),
    )
}

/// L'en-tête d'une section de la fiche (`RowHeader` : `text-heading-2`, à la gouttière des rangées).
pub fn section_header(title: String) -> Div {
    let p = theme::palette();
    div()
        .px(theme::ROW_GUTTER_DESKTOP)
        .mb(px(4.0))
        .flex()
        .items_center()
        .gap(px(10.0))
        // `text-heading-2` : 20, 650, −0,015 em.
        .child(tracked(&title, Face::scale(theme::HEADING_2, p.text_primary)))
}

/// La section entière ; rien tant que la série n'a pas dit ses saisons.
pub fn section(page: &MediaPage, view: &FicheView, cx: &mut Context<MediaPage>) -> Option<gpui::Stateful<Div>> {
    series_of(view)?;
    let seasons = page.seasons.seasons.get()?;
    if seasons.is_empty() {
        return None;
    }
    let open = page.open_season(view);
    // La saison marquée : celle de l'épisode ouvert, sinon celle de l'épisode à reprendre.
    let marked = if view.kind == "Episode" {
        view.season_id.clone()
    } else {
        page.actions
            .series
            .get()
            .and_then(|play| play.as_ref())
            .and_then(|_| seasons.iter().find(|season| season.selected))
            .map(|season| season.id.clone())
    };
    let tabs = div()
        .id("detail-seasons")
        .flex()
        .gap(px(8.0))
        .py(px(8.0))
        .horizontal_track()
        .track_scroll(&page.seasons.strip.scroll)
        .children(seasons.iter().enumerate().map(|(ix, season)| {
            let flags = (
                open.as_deref() == Some(season.id.as_str()),
                marked.as_deref() == Some(season.id.as_str()),
                page.seasons.cursor == Some(ix),
            );
            season_tab(season, flags, cx).opacity(page.seasons.strip.alpha(ix))
        }));
    // Le clavier (`season_keys.rs`) : Tab entre sur la bande, ← → visent, Entrée ouvre.
    let ids: Vec<String> = seasons.iter().map(|season| season.id.clone()).collect();
    let open_ix = open.as_ref().and_then(|id| ids.iter().position(|season| season == id));
    let tabs = match &page.seasons.focus {
        Some(focus) => tabs
            .track_focus(focus)
            .on_key_down(cx.listener(move |page, event, _, cx| page.season_key(event, &ids, open_ix, cx))),
        None => tabs,
    };
    let tabs = strip::wire(
        "detail.seasons",
        strip::track(tabs, MediaPage::SEASONS_STRIP, cx),
        MediaPage::SEASONS_STRIP,
        page,
        cx,
    );
    let open_card = open
        .as_ref()
        .and_then(|id| seasons.iter().find(|season| &season.id == id));
    let season_watched = open_card.is_some_and(|season| season.watched);
    let online = !super::state::offline(cx);
    // « Saison vue » (`btn btn-soft btn-sm`) : toute la saison ouverte d'un geste.
    let mark_season = open.clone().map(|season_id| {
        Button::new(
            "detail.season-watched",
            i18n::tr(if season_watched {
                "common:markSeasonUnwatched"
            } else {
                "common:markSeasonWatched"
            }),
        )
        .variant(ButtonVariant::Soft)
        .size(ButtonSize::Small)
        .icon(if season_watched {
            Icon::CheckCircleFill
        } else {
            Icon::CheckCircle
        })
        .on_click(cx.listener(move |page, _, _, cx| page.set_played(season_id.clone(), !season_watched, cx)))
    });
    let toolbar = div()
        .mb(px(12.0))
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_x(px(16.0))
        .gap_y(px(12.0))
        .child(div().flex_1().min_w_0().my(px(-8.0)).child(tabs))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(8.0))
                // Hors ligne : « Saison vue » et la sélection restent (le moteur tient « vu » sur l'appareil et
                // le rejoue au retour, J-5 ; la sélection retire de l'appareil, J-6) ; « garder la saison »
                // se tait — il demande au serveur.
                .children(mark_season)
                .children(super::selection::select_button(page, cx))
                .children(keep_season(page, view, open_card, cx).filter(|_| online)),
        );
    let current_episode = if view.kind == "Episode" {
        Some(view.id.clone())
    } else {
        page.actions
            .series
            .get()
            .and_then(|play| play.as_ref())
            .map(|play| play.episode_id.clone())
    };
    Some(
        div()
            .id("detail-seasons-section")
            .on_hover(cx.listener(|page, hovered: &bool, _, cx| page.hold_seasons(*hovered, cx)))
            .w_full()
            .flex()
            .flex_col()
            .child(section_header(i18n::tr("common:seasonsEpisodes")))
            .child(
                div()
                    .w_full()
                    .max_w(px(1392.0))
                    .px(theme::ROW_GUTTER_DESKTOP)
                    .py(px(12.0))
                    .child(toolbar)
                    .child(episode_list::list(page, current_episode.as_deref(), cx)),
            ),
    )
}

/// « 3 épisodes » — le nom accessible d'une pastille (à l'infobulle du kit, quand elle sera branchée).
#[allow(dead_code)]
fn tab_label(season: &FicheCard, marked: bool, watched: bool) -> String {
    let mut parts = vec![season.name.clone()];
    if let Some(count) = season.episode_count.filter(|count| *count > 0.0) {
        parts.push(t!("common:seasonTabEpisodes", count = count));
    }
    if marked {
        parts.push(i18n::tr("common:seasonTabCurrent"));
    } else if watched {
        parts.push(i18n::tr("common:seasonTabWatched"));
    }
    parts.join(", ")
}
