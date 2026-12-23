//! LA SAISON : son nom, ses épisodes en rubans bout à bout, le choix d'une autre saison (une pastille
//! chacune : celle qu'on regarde marquée d'un point, une saison vue de la coche, son nombre d'épisodes),
//! ses gestes, puis ses épisodes en grandes lignes. Sur une série comme sur un épisode (sa série).
use gpui::{AnyElement, Context, Div, SharedString, Stateful, Window, div, prelude::*, px};
use tentacle_client::{FicheCard, FicheView};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant};
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::wheel::HorizontalTrack;
use tentacle_gpui_kit::{Icon, bench, i18n, icon, t};

use super::MediaPage;
use super::geometry::{Geometry, PAD_LEFT, PAD_RIGHT};
use super::seasons_state::series_of;
use super::section::{framed, header};
use super::{episode_list, season_ribbons, strip};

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
        .h(px(36.0))
        .px(px(15.0))
        .rounded(theme::RADIUS_PILL)
        .text_size(px(13.5))
        .line_height(px(18.0))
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
                tab.bg(p.fill_subtle).hover(|style| style.bg(p.fill_medium))
            }
        })
        .active(|style| style.opacity(0.85))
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
        .children((count.filter(|count| *count > 0)).map(|count| div().text_color(quiet).child(count.to_string())))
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

/// La saison marquée : celle de l'épisode ouvert, sinon celle de l'épisode à reprendre.
fn marked_season(page: &MediaPage, view: &FicheView, seasons: &[FicheCard]) -> Option<String> {
    if view.kind == "Episode" {
        return view.season_id.clone();
    }
    page.actions.series.get()?.as_ref()?;
    seasons
        .iter()
        .find(|season| season.selected)
        .map(|season| season.id.clone())
}

/// Le choix de la saison ; rien quand il n'y en a qu'une.
fn tabs(
    page: &MediaPage,
    view: &FicheView,
    (seasons, open): (&[FicheCard], Option<&str>),
    cx: &mut Context<MediaPage>,
) -> Option<AnyElement> {
    if seasons.len() < 2 {
        return None;
    }
    let marked = marked_season(page, view, seasons);
    let row = div()
        .id("detail-seasons")
        .flex()
        .gap(px(8.0))
        .py(px(4.0))
        .pl(px(PAD_LEFT))
        .pr(px(PAD_RIGHT))
        .horizontal_track()
        .track_scroll(&page.seasons.strip.scroll)
        .children(seasons.iter().enumerate().map(|(ix, season)| {
            let flags = (
                open == Some(season.id.as_str()),
                marked.as_deref() == Some(season.id.as_str()),
                page.seasons.cursor == Some(ix),
            );
            season_tab(season, flags, cx).opacity(page.seasons.strip.alpha(ix))
        }));
    // Le clavier (`season_keys.rs`) : Tab entre sur la bande, ← → visent, Entrée ouvre.
    let ids: Vec<String> = seasons.iter().map(|season| season.id.clone()).collect();
    let open_ix = open.and_then(|id| ids.iter().position(|season| season == id));
    let row = match &page.seasons.focus {
        Some(focus) => row
            .track_focus(focus)
            .on_key_down(cx.listener(move |page, event, _, cx| page.season_key(event, &ids, open_ix, cx))),
        None => row,
    };
    Some(strip::wire("detail.seasons", row, MediaPage::SEASONS_STRIP, page, cx))
}

/// Les gestes sur toute la saison ouverte.
fn toolbar(page: &MediaPage, view: &FicheView, open: Option<&FicheCard>, cx: &mut Context<MediaPage>) -> Div {
    let online = !super::state::offline(cx);
    let mark = open.map(|season| {
        let (season_id, watched) = (season.id.clone(), season.watched);
        Button::new(
            "detail.season-watched",
            i18n::tr(if watched {
                "common:markSeasonUnwatched"
            } else {
                "mueDetail:markAllWatched"
            }),
        )
        .variant(ButtonVariant::Soft)
        .size(ButtonSize::Small)
        .icon(Icon::Checks)
        .on_click(cx.listener(move |page, _, _, cx| page.set_played(season_id.clone(), !watched, cx)))
    });
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(10.0))
        .children(mark)
        // Hors ligne, « garder la saison » se tait : il demande au serveur (J-5, J-6, M-14).
        .children(keep_season(page, view, open, cx).filter(|_| online))
        .children(super::selection::select_button(page, cx))
        .children(super::device_remove::season(page, view, open, cx))
}

/// La section entière ; rien tant que la série n'a pas dit ses saisons.
pub fn section(
    page: &MediaPage,
    view: &FicheView,
    geometry: &Geometry,
    window: &Window,
    cx: &mut Context<MediaPage>,
) -> Option<Stateful<Div>> {
    series_of(view)?;
    let seasons = page.seasons.seasons.get().filter(|seasons| !seasons.is_empty())?;
    let open = page.open_season(view);
    let card = open
        .as_ref()
        .and_then(|id| seasons.iter().find(|season| &season.id == id));
    let current = (view.kind == "Episode").then(|| view.id.clone());
    let name = card.map_or_else(|| i18n::tr("common:seasonsEpisodes"), |season| season.name.clone());
    let tabs = tabs(page, view, (seasons, open.as_deref()), cx);
    let toolbar = toolbar(page, view, card, cx);
    Some(
        div()
            .id("detail-seasons-section")
            .on_hover(cx.listener(|page, hovered: &bool, _, cx| page.hold_seasons(*hovered, cx)))
            .w_full()
            .flex()
            .flex_col()
            .child(header(name, Some(i18n::tr("mueDetail:seasonHint"))))
            .children(tabs.map(|tabs| div().w_full().mb(px(18.0)).child(tabs)))
            .children(season_ribbons::band(page, geometry, cx))
            .child(framed(toolbar).mt(px(22.0)).mb(px(10.0)))
            .child(framed(episode_list::list(
                page,
                current.as_deref(),
                geometry,
                window,
                cx,
            ))),
    )
}
