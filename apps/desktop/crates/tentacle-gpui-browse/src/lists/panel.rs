//! Le PANNEAU d'outils de Ma liste et de Mes favoris (`CollectionToolbarPanel`) et ce qui
//! l'entoure : le résumé de la bannière (`useSummaryLine`), les états vides (`WatchlistStates`).
//!
//! Le panneau EST la barre de la bibliothèque (`library::bar::BrowseBar`, sans le statut de
//! visionnage) : recherche, nombre, tri et sens, Favoris, Genres, Année, Note, Plateformes, filtres
//! posés ; Ma liste y pose ses étapes et son type (étage du bas) et grille ou liste (étage du haut).
use std::rc::Rc;

use gpui::{Context, Div, Entity, IntoElement, WeakEntity, Window, div, prelude::*, px};
use tentacle_client::{CommunityAnswer, CommunityIntent, LibraryFacet, UserList, UserListPage};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant};
use tentacle_gpui_kit::{Icon, components, engine, i18n, theme};

use super::ListPage;
use super::controls::{OnPick, kind_segments, segmented, stage_segments, view_segments};
use super::groups::group_picker;
use crate::library::bar::{BrowseBar, Slot};

/// « 29 titres · 8 en cours · 5 terminés » (Ma liste) ; « 12 titres · 31 h de films » (Mes
/// favoris, les heures entières des films). Les étapes vides se taisent.
pub(super) fn summary_facts(list: UserList, found: &UserListPage) -> Vec<String> {
    let summary = &found.summary;
    let total = summary.total.to_string();
    match list {
        UserList::Favorites => {
            let hours = (found.movie_minutes / 60.0).floor() as i64;
            [
                Some(i18n::tr_with("common:itemCount", &[("count", total)])),
                (hours > 0).then(|| i18n::tr_with("favorites:summaryMovieHours", &[("count", hours.to_string())])),
            ]
            .into_iter()
            .flatten()
            .collect()
        }
        UserList::Watchlist => [
            Some(i18n::tr_with("watchlist:statTotal", &[("count", total)])),
            (summary.in_progress > 0).then(|| {
                i18n::tr_with(
                    "watchlist:statInProgress",
                    &[("count", summary.in_progress.to_string())],
                )
            }),
            (summary.watched > 0)
                .then(|| i18n::tr_with("watchlist:statWatched", &[("count", summary.watched.to_string())])),
        ]
        .into_iter()
        .flatten()
        .collect(),
    }
}

/// Une clé choisie appliquée à la page (une page refermée : rien).
fn pick(page: &WeakEntity<ListPage>, apply: fn(&mut ListPage, &'static str, &mut Context<ListPage>)) -> OnPick {
    let page = page.clone();
    Rc::new(move |key, _, cx| {
        page.update(cx, |page, cx| apply(page, key, cx)).ok();
    })
}

/// Les emplacements que Ma liste remplit dans la barre de la bibliothèque, posés UNE fois : la
/// barre les redessine avec elle, d'après la page lue à ce moment-là. Étage du bas : les étapes
/// et le type (Ma liste), « Regrouper » (Mes favoris) ; étage du haut : grille ou liste.
pub(super) fn install_slots(bar: &Entity<BrowseBar>, list: UserList, cx: &mut Context<ListPage>) {
    let page = cx.entity().downgrade();
    let (for_segment, for_actions) = (page.clone(), page);
    let segment: Slot = Rc::new(move |_, cx| {
        let Some(page) = for_segment.upgrade() else {
            return div().into_any_element();
        };
        let (stage, kind, stages) = {
            let page = page.read(cx);
            let stages = page.found.get().map(|found| found.stages).unwrap_or_default();
            (page.query.stage, page.query.kind, stages)
        };
        let weak = page.downgrade();
        if list == UserList::Favorites {
            let mode = page.read(cx).query.group;
            let on_group = pick(&weak, |page, key, cx| {
                let mode = super::query::GROUP_MODES
                    .iter()
                    .find(|(_, known, _)| *known == key)
                    .map_or(tentacle_client::FavoritesGroupMode::None, |(mode, _, _)| *mode);
                page.set_group(mode, cx);
            });
            return group_picker(mode, on_group).into_any_element();
        }
        let on_stage = pick(&weak, |page, key, cx| page.set_query(|query| query.stage = key, cx));
        let on_kind = pick(&weak, |page, key, cx| page.set_query(|query| query.kind = key, cx));
        div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .child(segmented(
                "watchlist.stage",
                stage_segments(stage, &stages),
                stage,
                on_stage,
            ))
            .child(segmented("watchlist.kind", kind_segments(), kind, on_kind))
            .into_any_element()
    });
    // Partager, sélectionner, grille ou liste — absents sous les cases (la capsule les remplace).
    let actions: Slot = Rc::new(move |_, cx| {
        let Some(page) = for_actions.upgrade() else {
            return div().into_any_element();
        };
        let (list_view, selecting) = {
            let page = page.read(cx);
            (page.list_view, page.selecting)
        };
        if selecting {
            return div().into_any_element();
        }
        let weak = page.downgrade();
        let select = Button::new("list.select", i18n::tr("common:select"))
            .icon(Icon::CheckSquare)
            .size(ButtonSize::Small)
            .on_click(move |_, _, cx| {
                weak.update(cx, |page, cx| page.enter_selection(cx)).ok();
            });
        // `ShareMyListButton` : la pilule du socle, derrière le droit « Partage public ».
        let share = page.read(cx).share_allowed.then(|| {
            let label = match list {
                UserList::Watchlist => i18n::tr("common:shareMyList"),
                UserList::Favorites => i18n::tr("common:shareMyFavorites"),
            };
            Button::new("list.share", label)
                .icon(Icon::Link)
                .size(ButtonSize::Small)
                .on_click(move |_, _, cx| crate::share::link::open(list == UserList::Favorites, cx))
        });
        let on_view = pick(&page.downgrade(), |page, key, cx| page.set_list_view(key == "list", cx));
        let selected = if list_view { "list" } else { "grid" };
        div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .children(share)
            .child(select)
            .when(list == UserList::Watchlist, |row| {
                row.child(segmented("watchlist.view", view_segments(list_view), selected, on_view))
            })
            .into_any_element()
    });
    bar.update(cx, |bar, cx| {
        bar.set_segment(Some(segment), cx);
        bar.set_actions(Some(actions), cx);
    });
}

/// Le droit « Partage public » (`usePublicSharingAllowed`, la règle du moteur) : connu, la barre
/// se redessine avec « Partager ».
pub(super) fn ask_share_access(cx: &mut Context<ListPage>) {
    let client = engine::client(cx);
    cx.spawn(async move |page, cx| {
        let allowed = matches!(
            client.ask(CommunityIntent::ShareAccess).await,
            Ok(CommunityAnswer::ShareAccess(true))
        );
        let _ = page.update(cx, |page, cx| {
            page.share_allowed = allowed;
            page.bar.update(cx, |_, cx| cx.notify());
        });
    })
    .detach();
}

impl ListPage {
    /// Ce que la barre montre de la liste : l'invite, les genres des titres, le nombre retenu.
    pub(super) fn feed_bar(&self, found: &UserListPage, window: &mut Window, cx: &mut Context<Self>) {
        let name = match self.list {
            UserList::Watchlist => i18n::tr("common:myList"),
            UserList::Favorites => i18n::tr("common:myFavorites"),
        };
        let invite = i18n::tr_with("common:searchInLibrary", &[("name", name)]);
        let genres: Vec<LibraryFacet> = found
            .genres
            .iter()
            .map(|genre| LibraryFacet {
                id: genre.id.clone(),
                name: genre.name.clone(),
            })
            .collect();
        let (platforms, total) = (found.platforms.clone(), found.cards.len() as i64);
        self.bar.update(cx, |bar, cx| {
            bar.set_invite(invite, window, cx);
            bar.set_genres(genres, cx);
            bar.set_platforms(platforms, cx);
            bar.set_total(Some(total), cx);
        });
    }

    /// Rien à montrer : la liste est vide, une étape est vide, ou les filtres ne gardent rien.
    pub(super) fn empty_body(&self, found: &UserListPage, cx: &mut Context<Self>) -> Div {
        let stage_empty = match self.query.stage {
            "new" => Some("watchlist:stageEmptyNew"),
            "inProgress" => Some("watchlist:stageEmptyInProgress"),
            "watched" => Some("watchlist:stageEmptyWatched"),
            _ => None,
        };
        let body = match (found.total, stage_empty) {
            (0, _) => {
                let (empty, hint) = match self.list {
                    UserList::Watchlist => ("common:emptyWatchlist", "watchlist:emptyBody"),
                    UserList::Favorites => ("favorites:emptyTitle", "favorites:emptyBody"),
                };
                components::empty_state(i18n::tr(empty), i18n::tr(hint)).into_any_element()
            }
            (_, Some(message)) => div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(12.0))
                .py(px(48.0))
                .text_size(px(14.0))
                .text_color(theme::palette().text_secondary)
                .child(i18n::tr(message))
                .child(
                    Button::new("watchlist.show-all", i18n::tr("watchlist:showAll"))
                        .variant(ButtonVariant::Soft)
                        .on_click(cx.listener(|page, _, _, cx| page.set_query(|query| query.stage = "all", cx))),
                )
                .into_any_element(),
            // Les filtres ne gardent rien : la clé, comme en bibliothèque (`resetAll` du web : la
            // recherche, les filtres et le type).
            _ => div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(12.0))
                .child(components::empty_state(i18n::tr("common:noResults"), String::new()))
                .child(
                    Button::new("list.empty.reset", i18n::tr("common:resetFilters"))
                        .variant(ButtonVariant::Soft)
                        .on_click(cx.listener(|page, _, window, cx| {
                            page.bar.update(cx, |bar, cx| bar.reset_all(window, cx));
                            page.set_query(|query| query.kind = "all", cx);
                        })),
                )
                .into_any_element(),
        };
        div().child(body)
    }
}
