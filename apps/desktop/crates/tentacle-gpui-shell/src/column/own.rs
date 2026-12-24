//! LA LISTE DE LA COQUILLE : les destinations du moteur et les pages des extensions, dans l'ordre choisi
//! (`arrange.rs`), et ce qui en est retiré, pour « Autres ». Ce qu'une zone pose à sa place : `kit::column`.
use gpui::App;
use tentacle_client::NavBarView;
use tentacle_gpui_kit::column::{ColumnEntry, ColumnSection};
use tentacle_gpui_kit::icons::Icon;
use tentacle_gpui_kit::{bar, i18n};

use super::Column;
use super::arrange::{self, Kind};
use crate::nav_rules::{filled_icon, library_icon};

/// Ce que la colonne montre, et ce qu'elle range sous « Autres ».
pub(super) struct Lists {
    pub sections: Vec<ColumnSection>,
    pub others: Vec<ColumnEntry>,
}

/// Toutes les destinations que le moteur connaît, dans SON ordre (l'éditeur s'en sert aussi).
pub(crate) fn entries_of(view: &NavBarView) -> Vec<(String, ColumnEntry)> {
    let named = |key: &str, label: String, glyph: Icon, address: String| {
        let entry = ColumnEntry::new(format!("nav-tab-{key}"), label, glyph, address);
        (key.to_owned(), entry.filled(filled_icon(glyph)))
    };
    let fixed = [
        ("home", "nav:home", Icon::House, "/"),
        ("recommendations", "nav:forYou", Icon::Sparkle, "/recommendations"),
        ("watchlist", "common:myList", Icon::BookmarkSimple, "/watchlist"),
        ("favorites", "nav:myFavorites", Icon::Heart, "/favorites"),
    ];
    fixed
        .into_iter()
        .map(|(key, label, glyph, address)| named(key, i18n::tr(label), glyph, address.to_owned()))
        .chain(view.libraries.iter().map(|library| {
            named(
                &library.key,
                library.name.clone(),
                library_icon(library.collection_type.as_deref()),
                format!("/library/{}", library.id),
            )
        }))
        .collect()
}

/// Une page d'extension, en ligne de colonne.
fn page_entry(page: bar::BarPage) -> ColumnEntry {
    ColumnEntry::new(format!("nav-tab-page-{}", page.key), page.label, page.icon, page.path)
}

impl Column {
    /// La liste de la coquille : tout, dans l'ordre choisi (`arrange.rs`).
    pub(super) fn own(&self, offline: bool, cx: &App) -> Lists {
        if offline {
            let entries = crate::offline_nav::entries(cx);
            return Lists {
                sections: vec![ColumnSection::new(entries)],
                others: Vec::new(),
            };
        }
        let Some(view) = self.bar.get() else {
            let home = ColumnEntry::new("nav-tab-home", i18n::tr("nav:home"), Icon::House, "/");
            return Lists {
                sections: vec![ColumnSection::new(vec![home.filled(Icon::HouseFill)])],
                others: Vec::new(),
            };
        };
        let mut all = entries_of(view);
        all.extend(
            bar::pages(cx)
                .into_iter()
                .map(|page| (arrange::page_key(&page.key), page_entry(page))),
        );
        let keys = self.keys(cx);
        let entry = |key: &String| {
            let found = all.iter().find(|(known, _)| known == key);
            found.map(|(_, entry)| entry.clone())
        };
        let sections = arrange::groups(&keys).into_iter().map(|(kind, run)| {
            let entries = run.iter().filter_map(entry).collect();
            match kind {
                Some(Kind::Library) => ColumnSection::titled(i18n::tr("nav:libraries"), entries),
                Some(Kind::Page) => ColumnSection::titled(i18n::tr("nav:extensions"), entries),
                Some(Kind::Place) | None => ColumnSection::new(entries),
            }
        });
        let sections = sections.filter(|section| !section.entries.is_empty()).collect();
        let hidden = all.iter().filter(|(key, _)| !keys.contains(key));
        let others = hidden.map(|(_, entry)| entry.clone()).collect();
        Lists { sections, others }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::rc::Rc;

    use gpui::{AppContext, TestAppContext};
    use tentacle_client::NavBarLibrary;
    use tentacle_gpui_kit::device::{self, DeviceStore};
    use tentacle_gpui_kit::engine::Resource;

    use super::super::arrange::{ORDER_KEY, page_key};
    use super::*;

    #[derive(Default)]
    struct Memory(RefCell<HashMap<String, String>>);

    impl DeviceStore for Memory {
        fn get(&self, key: &str) -> Option<String> {
            self.0.borrow().get(key).cloned()
        }
        fn set(&self, key: &str, value: &str) {
            self.0.borrow_mut().insert(key.to_owned(), value.to_owned());
        }
        fn remove(&self, key: &str) {
            self.0.borrow_mut().remove(key);
        }
    }

    fn library(id: &str) -> NavBarLibrary {
        NavBarLibrary {
            key: format!("lib-{id}"),
            id: id.to_owned(),
            name: id.to_owned(),
            collection_type: None,
            count: 3,
            artwork_url: None,
            watchable: true,
            pinned: true,
        }
    }

    /// Les adresses de la colonne, de haut en bas, pour cet ordre gardé sur l'appareil.
    fn read(order: &[&str], cx: &mut TestAppContext) -> Vec<String> {
        let store = Memory::default();
        store.set(ORDER_KEY, &serde_json::json!({ "order": order }).to_string());
        cx.update(|cx| {
            device::install(Rc::new(store), cx);
            bar::set_pages(
                cx,
                vec![bar::BarPage {
                    key: "x:/x".into(),
                    label: "X".into(),
                    icon: Icon::PuzzlePiece,
                    path: "/x".to_owned(),
                    in_bar: true,
                    pinnable: true,
                    group: "X".into(),
                }],
            );
            let column = cx.new(Column::new);
            column.update(cx, |column, cx| {
                // Le moteur rend SES destinations dans l'ordre choisi ; les pages n'en sont pas.
                let known = ["home", "watchlist", "lib-a", "lib-b"].map(str::to_owned);
                let order: Vec<String> = order.iter().map(|key| (*key).to_owned()).collect();
                column.bar = Resource::ready(NavBarView {
                    bar: arrange::arranged(&known, &[], &order),
                    libraries: vec![library("a"), library("b")],
                    lists: Vec::new(),
                });
                let lists = column.own(false, cx);
                let shown = lists.sections.into_iter().flat_map(|section| section.entries);
                shown.map(|entry| entry.address).collect()
            })
        })
    }

    #[gpui::test]
    fn the_column_shows_the_kept_order_to_the_letter(cx: &mut TestAppContext) {
        // LA panne du 24/12 : la colonne se rangeait par genre, et l'outil ne déplaçait plus rien.
        let page = page_key("x:/x");
        let mixed = ["lib-a", page.as_str(), "home", "lib-b", "watchlist"];
        assert_eq!(read(&mixed, cx), ["/library/a", "/x", "/", "/library/b", "/watchlist"]);
        let above = ["lib-b", "lib-a", "home", "watchlist", page.as_str()];
        assert_eq!(read(&above, cx), ["/library/b", "/library/a", "/", "/watchlist", "/x"]);
        assert_eq!(read(&[], cx), ["/", "/watchlist", "/library/a", "/library/b", "/x"]);
    }
}
