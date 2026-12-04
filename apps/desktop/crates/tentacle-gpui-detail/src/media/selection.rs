//! « SÉLECTIONNER » des épisodes (`EpisodeList.tsx`, REC-44) : le bouton de la saison ouverte ouvre le
//! mode sélection — chaque ligne porte sa case, un clic coche au lieu de lire —, et la barre des
//! gestes groupés se pose en bas de la page (`WatchedSelectionToolbar` dans `SelectionBarFrame`) :
//! le compte, « Tout sélectionner », « Annuler », « Marquer comme vu » (la teinte franche), « Marquer
//! comme non vu ». Changer de saison referme la sélection.
//!
//! « Garder la sélection hors ligne » (`downloadSelection`, là où le hors ligne se montre) ouvre la
//! feuille du hors ligne en mode saison, les seuls épisodes choisis cochés. « Retirer (N) » (J-6) retire
//! de l'appareil ce que la sélection y garde, confirmé. Hors ligne, la barre reste : « vu / non vu » est
//! tenu par l'appareil (J-5), garder se tait.
use std::collections::BTreeSet;

use gpui::{Context, Div, div, prelude::*, px};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant};
use tentacle_gpui_kit::engine::Loadable;
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, bench, i18n};

use super::MediaPage;
use tentacle_gpui_kit::components::Floats as _;

impl MediaPage {
    pub(crate) fn toggle_selected(&mut self, episode_id: &str, cx: &mut Context<Self>) {
        if let Some(selection) = self.seasons.selection.as_mut()
            && !selection.remove(episode_id)
        {
            selection.insert(episode_id.to_owned());
        }
        cx.notify();
    }

    fn episode_ids(&self) -> Vec<String> {
        match self.seasons.episodes.state() {
            Loadable::Ready(episodes) => episodes.iter().map(|episode| episode.id.clone()).collect(),
            _ => Vec::new(),
        }
    }

    /// Vu ou non vu pour toute la sélection, puis le mode se referme.
    fn mark_selection(&mut self, on: bool, cx: &mut Context<Self>) {
        let chosen: Vec<String> = self.seasons.selection.take().into_iter().flatten().collect();
        for id in chosen {
            self.set_played(id, on, cx);
        }
        cx.notify();
    }
}

/// Le bouton « Sélectionner » de la saison ouverte (`btn btn-soft btn-sm`), hors du mode seulement.
pub fn select_button(page: &MediaPage, cx: &mut Context<MediaPage>) -> Option<Button> {
    let has_episodes = matches!(page.seasons.episodes.state(), Loadable::Ready(episodes) if !episodes.is_empty());
    (has_episodes && page.seasons.selection.is_none()).then(|| {
        Button::new("detail.season-select", i18n::tr("common:select"))
            .variant(ButtonVariant::Soft)
            .size(ButtonSize::Small)
            .icon(Icon::CheckSquare)
            .on_click(cx.listener(|page, _, _, cx| {
                page.seasons.selection = Some(BTreeSet::new());
                cx.notify();
            }))
    })
}

/// La barre des gestes groupés, en bas et au centre de la page ; rien hors du mode sélection.
pub fn bar(page: &MediaPage, cx: &mut Context<MediaPage>) -> Option<Div> {
    let count = page.seasons.selection.as_ref()?.len();
    let p = theme::palette();
    let idle = count == 0;
    let all = page.episode_ids();
    let small = |id: &'static str, key: &str, variant: ButtonVariant| {
        Button::new(id, i18n::tr(key)).variant(variant).size(ButtonSize::Small)
    };
    // La barre flotte sur les épisodes : elle arrête le clic et le survol (H-29, « Tout marquer comme vu »).
    let toolbar = div()
        .floats()
        .relative()
        .children(bench::probe("detail.selection-bar"))
        .max_w_full()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_x(px(20.0))
        .gap_y(px(8.0))
        .py(px(8.0))
        .pl(px(20.0))
        .pr(px(8.0))
        .rounded(px(20.0))
        .bg(p.surface_modal)
        .border_1()
        .border_color(p.border_subtle)
        .shadow(theme::shadow_dropdown())
        .child(
            div()
                .text_size(px(14.0))
                .font_weight(WEIGHT_SEMIBOLD)
                .text_color(p.text_primary)
                .child(i18n::tr_with("common:selectedCount", &[("count", count.to_string())])),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(6.0))
                .child(
                    small("detail.selection.all", "common:selectAll", ButtonVariant::Ghost).on_click(cx.listener(
                        move |page, _, _, cx| {
                            page.seasons.selection = Some(all.iter().cloned().collect());
                            cx.notify();
                        },
                    )),
                )
                .child(
                    small("detail.selection.cancel", "common:cancel", ButtonVariant::Soft).on_click(cx.listener(
                        |page, _, _, cx| {
                            page.seasons.selection = None;
                            cx.notify();
                        },
                    )),
                )
                .children(keep_selection(page, cx))
                .child(
                    small("detail.selection.watched", "common:markWatched", ButtonVariant::Accent)
                        .disabled(idle)
                        .on_click(cx.listener(|page, _, _, cx| page.mark_selection(true, cx))),
                )
                .child(
                    small(
                        "detail.selection.unwatched",
                        "common:markUnwatched",
                        ButtonVariant::Soft,
                    )
                    .disabled(idle)
                    .on_click(cx.listener(|page, _, _, cx| page.mark_selection(false, cx))),
                )
                .children(remove_selection(page, cx)),
        );
    Some(
        div()
            .absolute()
            .left_0()
            .right_0()
            .bottom(px(24.0))
            .px(px(16.0))
            .flex()
            .justify_center()
            .child(toolbar),
    )
}

/// « Garder la sélection hors ligne » : la feuille du hors ligne (action NOMMÉE, aucune dépendance
/// entre zones), mode saison, la sélection seule cochée ; puis le mode se referme.
fn keep_selection(page: &MediaPage, cx: &mut Context<MediaPage>) -> Option<Button> {
    // Hors ligne, garder demande au serveur : le bouton se tait.
    if !page.offline_shown(cx) || super::state::offline(cx) {
        return None;
    }
    let view = page.view.get()?;
    let season_id = page.seasons.open_season_id()?.to_owned();
    let series_id = view.series_id.clone().unwrap_or_else(|| view.id.clone());
    // K-3 : un épisode déjà sur l'appareil ou en route ne repart pas — seuls les autres sont proposés.
    let picked: Vec<String> = page
        .seasons
        .selection
        .iter()
        .flatten()
        .filter(|id| page.device_keepable(id, cx))
        .cloned()
        .collect();
    let keepable = picked.len();
    let data = serde_json::json!({
        "item_id": season_id,
        "title": i18n::tr_with("downloads:dialogTitleSelection", &[("count", keepable.to_string())]),
        "season": true,
        "series_id": series_id,
        "picked": picked,
    });
    Some(
        Button::new("detail.selection.keep", i18n::tr("downloads:downloadSelection"))
            .variant(ButtonVariant::Soft)
            .size(ButtonSize::Small)
            .disabled(keepable == 0)
            .on_click(cx.listener(move |page, _, _, cx| {
                page.seasons.selection = None;
                cx.notify();
                if let Ok(action) = cx.build_action("offline::KeepOffline", Some(data.clone())) {
                    cx.defer(move |cx| cx.dispatch_action(action.as_ref()));
                }
            })),
    )
}

/// « Retirer (N) » (J-6) : la sélection qui est SUR l'appareil (le compte ne dit qu'elle), en dernier et
/// à part — un filet la sépare des gestes « vu » ; rien si la saison n'a aucun épisode gardé.
fn remove_selection(page: &MediaPage, cx: &mut Context<MediaPage>) -> Option<Div> {
    let episodes = match page.seasons.episodes.state() {
        Loadable::Ready(episodes) => episodes,
        _ => return None,
    };
    let kept: Vec<(String, i64)> = episodes
        .iter()
        .filter_map(|episode| Some((episode.id.clone(), page.device_file(&episode.id, cx)?)))
        .collect();
    if kept.is_empty() {
        return None;
    }
    let chosen: Vec<(String, i64)> = kept
        .into_iter()
        .filter(|(id, _)| {
            page.seasons
                .selection
                .as_ref()
                .is_some_and(|picked| picked.contains(id))
        })
        .collect();
    let count = chosen.len();
    let p = theme::palette();
    Some(
        div()
            .flex()
            .items_center()
            .gap(px(6.0))
            .child(div().w(px(1.0)).h(px(20.0)).mx(px(2.0)).bg(p.border_subtle))
            .child(
                div()
                    .id("detail.selection.remove-tip")
                    .tooltip(tentacle_gpui_kit::components::tip(i18n::tr("offline:remove")))
                    .child(
                        Button::new(
                            "detail.selection.remove",
                            tentacle_gpui_kit::t!("offline:bulkRemove", count = count),
                        )
                        .variant(ButtonVariant::Danger)
                        .size(ButtonSize::Small)
                        .icon(Icon::Trash)
                        .disabled(count == 0)
                        .on_click(cx.listener(move |page, _, _, cx| {
                            page.remove_from_device(chosen.clone(), None, cx);
                        })),
                    ),
            ),
    )
}
