//! Ce qui entoure une liste : sa phrase, ses gestes, ce qu'elle pose dans la barre, ses états vides.
//!
//! La barre EST celle de la bibliothèque (`library::bar::BrowseBar`) : une liste y met en tête ses étapes ou
//! son bilan, et ses tris dans le tiroir.
use std::rc::Rc;

use gpui::{Context, Div, Entity, IntoElement, WeakEntity, Window, div, prelude::*, px};
use tentacle_client::{CommunityAnswer, CommunityIntent, LibraryFacet, ListPresence, UserList, UserListPage};
use tentacle_gpui_kit::components::{Button, ButtonVariant, Chip};
use tentacle_gpui_kit::{Icon, components, engine, i18n, t, theme};

use super::ListPage;
use super::controls::{OnPick, kind_segments, segmented, stage_segments, view_segments};
use super::groups::group_picker;
use super::tiles::favorites_tiles;
use super::{absent, presence};
use crate::library::bar::{BrowseBar, Slot};
use crate::library::length;

/// La phrase sous le nom : « 7 titres, 7 h 26. La longueur de chaque ruban, c'est la durée du film. » (Ma
/// liste) ; « 12 titres, 31 h de films. Ceux qu'on montre aux amis. » (Mes favoris). Les étapes vides se taisent.
pub(super) fn summary(list: UserList, found: &UserListPage, list_view: bool) -> String {
    let summary = &found.summary;
    let total = summary.total.to_string();
    let count = |key: &str, count: usize| (count > 0).then(|| i18n::tr_with(key, &[("count", count.to_string())]));
    let time = length((found.movie_minutes * 600_000_000.0) as i64);
    let on_demand = count("mue:library.onDemandCount", found.presence.on_demand_total);
    let facts = match list {
        UserList::Favorites => vec![
            Some(i18n::tr_with("common:itemCount", &[("count", total)])),
            time.map(|time| t!("mue:library.ofFilms", time = time)),
            on_demand,
        ],
        UserList::Watchlist => vec![
            Some(i18n::tr_with("watchlist:statTotal", &[("count", total)])),
            time,
            count("watchlist:statInProgress", summary.in_progress),
            count("watchlist:statWatched", summary.watched),
            on_demand,
        ],
    };
    let facts = facts.into_iter().flatten().collect::<Vec<_>>().join(", ");
    match list {
        UserList::Favorites => format!("{facts}. {}", t!("mue:library.favoritesLead")),
        UserList::Watchlist if list_view => format!("{facts}. {}", t!("mue:library.ribbonLead")),
        UserList::Watchlist => format!("{facts}."),
    }
}

/// Rien de ce côté-ci : une phrase, et sous elle de quoi en sortir.
fn emptied(message: String) -> Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(12.0))
        .py(px(48.0))
        .text_size(px(14.0))
        .text_color(theme::palette().text_secondary)
        .child(message)
}

/// Une clé choisie appliquée à la page (une page refermée : rien).
fn pick(page: &WeakEntity<ListPage>, apply: fn(&mut ListPage, &'static str, &mut Context<ListPage>)) -> OnPick {
    let page = page.clone();
    Rc::new(move |key, _, cx| {
        page.update(cx, |page, cx| apply(page, key, cx)).ok();
    })
}

/// Les emplacements que la liste remplit dans la barre, posés UNE fois : la barre les redessine avec elle,
/// d'après la page lue à ce moment-là. En tête : les étapes (Ma liste), le bilan (Mes favoris) ; dans le
/// tiroir : le type, le regroupement ; à droite : sélectionner, grille ou liste.
pub(super) fn install_slots(bar: &Entity<BrowseBar>, list: UserList, cx: &mut Context<ListPage>) {
    let page = cx.entity().downgrade();
    let (for_segment, for_drawer, for_actions) = (page.clone(), page.clone(), page);
    let segment: Slot = Rc::new(move |_, cx| {
        let Some(page) = for_segment.upgrade() else {
            return div().into_any_element();
        };
        let weak = page.downgrade();
        let page = page.read(cx);
        let row = div().flex().flex_wrap().items_center().gap(px(8.0));
        // Sur le serveur, à la demande : la première question d'une liste qui a des deux.
        let sides = page.found.get().map(|found| found.presence).unwrap_or_default();
        let sides = presence::segments(page.query.presence, &sides);
        let on_side = pick(&weak, |page, key, cx| {
            if let Some(wanted) = presence::of_key(key) {
                page.set_presence(wanted, cx);
            }
        });
        let side = presence::key_of(page.query.presence);
        let row = row.when(!sides.is_empty(), |row| {
            row.child(segmented("list.presence", sides, side, on_side))
        });
        if list == UserList::Favorites {
            let tiles = page.found.get().map(|found| found.tiles).unwrap_or_default();
            return row.child(favorites_tiles(&weak, &tiles, cx)).into_any_element();
        }
        let stages = page.found.get().map(|found| found.stages).unwrap_or_default();
        let stage = page.query.stage;
        let tabs = stage_segments(stage, &stages);
        let on_stage = pick(&weak, |page, key, cx| page.set_query(|query| query.stage = key, cx));
        row.when(!tabs.is_empty(), |row| {
            row.child(segmented("watchlist.stage", tabs, stage, on_stage))
        })
        .into_any_element()
    });
    let drawer: Slot = Rc::new(move |_, cx| {
        let Some(page) = for_drawer.upgrade() else {
            return div().into_any_element();
        };
        let weak = page.downgrade();
        let query = page.read(cx).query.clone();
        if list == UserList::Favorites {
            let on_group = pick(&weak, |page, key, cx| {
                let mode = super::query::GROUP_MODES
                    .iter()
                    .find(|(_, known, _)| *known == key)
                    .map_or(tentacle_client::FavoritesGroupMode::None, |(mode, _, _)| *mode);
                page.set_group(mode, cx);
            });
            return group_picker(query.group, on_group).into_any_element();
        }
        let on_kind = pick(&weak, |page, key, cx| page.set_query(|query| query.kind = key, cx));
        segmented("watchlist.kind", kind_segments(), query.kind, on_kind).into_any_element()
    });
    // Sélectionner, grille ou liste — absents sous les cases (la capsule les remplace).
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
        let select = Chip::new("list.select", t!("mue:library.select"))
            .icon(Icon::CheckSquare)
            .on_click(move |_, _, cx| {
                weak.update(cx, |page, cx| page.enter_selection(cx)).ok();
            });
        let on_view = pick(&page.downgrade(), |page, key, cx| page.set_list_view(key == "list", cx));
        let selected = if list_view { "list" } else { "grid" };
        div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .child(select)
            .when(list == UserList::Watchlist, |row| {
                row.child(segmented("watchlist.view", view_segments(list_view), selected, on_view))
            })
            .into_any_element()
    });
    bar.update(cx, |bar, cx| {
        bar.set_segment(Some(segment), cx);
        bar.set_drawer(Some(drawer), cx);
        bar.set_actions(Some(actions), cx);
    });
}

/// Le droit « Partage public » (`usePublicSharingAllowed`, la règle du moteur) : connu, la page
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
            cx.notify();
        });
    })
    .detach();
}

impl ListPage {
    /// Les gestes de la page, à droite de son nom : « Partager » (derrière le droit « Partage public »), et pour
    /// Ma liste « Lancer la soirée ».
    pub(super) fn head_gestures(&self, some: bool, cx: &mut Context<Self>) -> Div {
        let likes = self.list == UserList::Favorites;
        let share = (some && self.share_allowed).then(|| {
            Button::new("list.share", t!("mue:library.share"))
                .icon(Icon::ShareNetwork)
                .on_click(move |_, _, cx| crate::share::link::open(likes, cx))
        });
        // Une soirée se joue de ce qui est là.
        let playable = self
            .found
            .get()
            .is_some_and(|found| found.total > found.presence.on_demand_total);
        let evening = (some && playable && !likes).then(|| {
            Button::new("list.evening", t!("mue:library.evening"))
                .variant(ButtonVariant::Play)
                .icon(Icon::PlayFill)
                .on_click(cx.listener(|page, _, _, cx| page.start_evening(cx)))
        });
        div().flex().flex_none().gap(px(10.0)).children(share).children(evening)
    }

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
        // L'autre côté de la liste a des titres, celui-ci non.
        let side = absent::nothing(self.query.presence, &found.presence);
        if let Some(message) = side.filter(|_| found.total > 0) {
            let show = Button::new("list.show-all", i18n::tr("watchlist:showAll"))
                .variant(ButtonVariant::Soft)
                .on_click(cx.listener(|page, _, _, cx| page.set_presence(ListPresence::All, cx)));
            return emptied(i18n::tr(message)).child(show);
        }
        let body = match (found.total, stage_empty) {
            (0, _) => {
                let (empty, hint) = match self.list {
                    UserList::Watchlist => ("common:emptyWatchlist", "watchlist:emptyBody"),
                    UserList::Favorites => ("favorites:emptyTitle", "favorites:emptyBody"),
                };
                components::empty_state(i18n::tr(empty), i18n::tr(hint)).into_any_element()
            }
            (_, Some(message)) => emptied(i18n::tr(message))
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
