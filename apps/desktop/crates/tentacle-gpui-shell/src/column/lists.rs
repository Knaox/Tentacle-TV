//! Le MILIEU de la colonne : la navigation, les bibliothèques et les extensions dans l'ordre de
//! l'utilisateur, puis « Autres » — ce qu'il en a retiré reste à deux clics. Il défile seul : à la
//! taille minimale de la fenêtre, tout reste atteignable.
use gpui::{App, Bounds, Context, Div, SharedString, Stateful, canvas, div, fill, point, prelude::*, px, size};
use serde_json::json;
use tentacle_client::NavBarView;
use tentacle_gpui_kit::column::{self, ColumnEntry, ColumnSection, SectionAction};
use tentacle_gpui_kit::components::IconButton;
use tentacle_gpui_kit::icons::Icon;
use tentacle_gpui_kit::{bar, connectivity, i18n, route, theme};

use super::Column;
use super::pill::Lit;
use super::row::{caption, row};
use crate::nav_menu::NavMenu;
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

/// La liste de la coquille. PUR hors des pages des extensions.
pub(super) fn own(view: Option<&NavBarView>, offline: bool, cx: &App) -> Lists {
    if offline {
        let entries = crate::offline_nav::entries(cx);
        return Lists {
            sections: vec![ColumnSection::new(entries)],
            others: Vec::new(),
        };
    }
    let Some(view) = view else {
        let home = ColumnEntry::new("nav-tab-home", i18n::tr("nav:home"), Icon::House, "/");
        return Lists {
            sections: vec![ColumnSection::new(vec![home.filled(Icon::HouseFill)])],
            others: Vec::new(),
        };
    };
    let all = entries_of(view);
    let shown = |library: bool| -> Vec<ColumnEntry> {
        let keys = view.bar.iter().filter(|key| key.starts_with("lib-") == library);
        keys.filter_map(|key| all.iter().find(|(known, _)| known == key))
            .map(|(_, entry)| entry.clone())
            .collect()
    };
    let hidden = all.iter().filter(|(key, _)| !view.bar.contains(key));
    let mut others: Vec<ColumnEntry> = hidden.map(|(_, entry)| entry.clone()).collect();
    let pages = |in_bar: bool| {
        bar::pages(cx)
            .into_iter()
            .filter(move |page| page.in_bar == in_bar)
            .map(|page| ColumnEntry::new(format!("nav-tab-page-{}", page.key), page.label, page.icon, page.path))
    };
    others.extend(pages(false));
    let titled = |key: &str, entries: Vec<ColumnEntry>| ColumnSection::titled(i18n::tr(key), entries);
    let mut sections = vec![
        ColumnSection::new(shown(false)),
        titled("nav:libraries", shown(true)),
        titled("nav:extensions", pages(true).collect()),
    ];
    sections.retain(|section| !section.entries.is_empty());
    Lists { sections, others }
}

/// L'entrée allumée : celle de la page ; sur une fiche ou une personne, la dernière section d'où l'on
/// vient — on sait toujours où l'on est. PUR sur ses entrées.
fn current(addresses: &[&str], cx: &App) -> Option<String> {
    let here = route::current(cx).path;
    let lit = |path: &str| {
        addresses
            .iter()
            .find(|address| **address == path)
            .map(|found| (*found).to_owned())
    };
    if let Some(found) = lit(&here) {
        return Some(found);
    }
    let within = ["/media/", "/person/", "/octave/"]
        .iter()
        .any(|prefix| here.starts_with(prefix));
    within
        .then(|| route::trail(cx).find_map(|visited| lit(&visited.path)))
        .flatten()
}

/// La page d'une ligne se PRÉPARE quand on la vise (`route::aimed`) ; celle d'une extension, par l'action
/// nommée de la zone qui la fournit.
fn warming(line: Stateful<Div>, entry: &ColumnEntry) -> Stateful<Div> {
    if !entry.key.starts_with("nav-tab-page-") {
        return route::aimed(line, entry.address.clone());
    }
    let nav = entry.address.clone();
    line.on_hover(move |hovered, _, cx| {
        let data = json!({ "nav": nav });
        if let (true, Ok(action)) = (*hovered, cx.build_action("extensions::Warm", Some(data))) {
            cx.dispatch_action(action.as_ref());
        }
    })
}

/// Le geste d'un groupe, au bout de son intertitre.
fn section_action(action: SectionAction) -> impl IntoElement {
    let run = action.run;
    div()
        .relative()
        .my(px(-9.0))
        .mr(px(-8.0))
        .child(crate::nav_places::place(action.key.clone()))
        .child(
            IconButton::new(action.key, action.icon)
                .size(tentacle_gpui_kit::components::ButtonSize::Small)
                .title(action.title)
                .on_click(move |_, window, cx| run(window, cx)),
        )
}

/// Le compteur d'une page ajoutée (`bar::set_page_counts`), discret ; repliée, un point en coin.
fn tally(count: String, thin: bool) -> Div {
    let p = theme::palette();
    if thin {
        return div()
            .absolute()
            .top(px(6.0))
            .right(px(9.0))
            .size(px(7.0))
            .rounded(theme::RADIUS_PILL)
            .bg(p.accent);
    }
    div()
        .flex_none()
        .text_size(px(12.5))
        .font_weight(theme::WEIGHT_650)
        .text_color(p.accent)
        .child(count)
}

impl Column {
    pub(super) fn middle(&self, thin: bool, cx: &mut Context<Self>) -> Div {
        let path = route::current(cx).path;
        let offline = connectivity::offline(cx);
        let zone = column::sections(&path, cx);
        let lists = zone.map_or_else(
            || own(self.bar.get(), offline, cx),
            |sections| Lists {
                sections,
                others: Vec::new(),
            },
        );
        let shown = lists
            .sections
            .iter()
            .flat_map(|section| &section.entries)
            .chain(&lists.others);
        let addresses: Vec<&str> = shown.map(|entry| entry.address.as_str()).collect();
        let lit = current(&addresses, cx);
        let on = |entry: &ColumnEntry| lit.as_deref() == Some(entry.address.as_str());
        let counts = bar::page_counts(cx);
        let line = |entry: &ColumnEntry| {
            let is_on = on(entry);
            let glyph = entry.filled.filter(|_| is_on).unwrap_or(entry.icon);
            let line = row(entry.key.clone(), glyph, entry.label.clone(), Lit::flowing(is_on), thin);
            // Le compteur d'une extension au bout de sa ligne ; la ligne part à l'appui (`route::leads`).
            let line = line.children(counts.get(&entry.address).map(|count| tally(count.clone(), thin)));
            let line = route::leads(line, entry.address.clone());
            let line = match entry.on_menu.clone() {
                Some(menu) => line.on_mouse_down(gpui::MouseButton::Right, move |event, window, cx| {
                    cx.stop_propagation();
                    menu(event.position, window, cx);
                }),
                None => line,
            };
            let line = match &entry.dress {
                Some(dress) => dress(line),
                None => line,
            };
            warming(line, entry)
        };
        let customizable = self.customizable(cx);
        // « Personnaliser » vit au bout de l'intertitre des bibliothèques ; toutes retirées, à « Autres ».
        let libraries = i18n::tr("nav:libraries");
        let holder = lists
            .sections
            .iter()
            .position(|section| section.title.as_deref() == Some(libraries.as_str()));
        let button = customizable && !thin;
        let mut out = div()
            .id("column-middle")
            .size_full()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .overflow_y_scroll()
            .track_scroll(&self.scroll);
        for (index, section) in lists.sections.iter().enumerate() {
            let title = caption(section.title.clone(), thin)
                .map(|title| title.when(button && holder == Some(index), |title| title.child(self.customize(cx))))
                .map(|title| title.children(section.action.clone().filter(|_| !thin).map(section_action)));
            out = out.children(title).children(section.entries.iter().map(line));
        }
        if !lists.others.is_empty() {
            // La page courante est rangée là : « Autres » reste ouvert, elle s'y voit.
            let unfolded = self.others || lists.others.iter().any(on);
            let glyph = if unfolded { Icon::CaretDown } else { Icon::CaretRight };
            let others = row(
                "nav-more".into(),
                glyph,
                SharedString::from(i18n::tr("mue:column.others")),
                Lit::Off,
                thin,
            )
            .when(button && holder.is_none(), |line| line.child(self.customize(cx)))
            .on_click(cx.listener(|nav, _, _, cx| {
                nav.others = !nav.others;
                cx.notify();
            }));
            out = out.child(others);
            if unfolded {
                out = out.children(lists.others.iter().map(line));
            }
        }
        div().relative().flex_1().min_h_0().child(out).child(self.edges())
    }

    /// Un filet en haut ou en bas de la liste quand il en reste au-delà : sans lui, à la taille minimale de la
    /// fenêtre, rien ne dit qu'elle défile. Lu à la PEINTURE : la liste vient d'être posée.
    fn edges(&self) -> gpui::Canvas<()> {
        let (scroll, line) = (self.scroll.clone(), theme::palette().border_subtle);
        canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                let (top, most) = (-scroll.offset().y, scroll.max_offset().y);
                let mut rule = |y| {
                    let rule = Bounds::new(point(bounds.left(), y), size(bounds.size.width, px(1.0)));
                    window.paint_quad(fill(rule, line));
                };
                if top > px(1.0) {
                    rule(bounds.top());
                }
                if most - top > px(1.0) {
                    rule(bounds.bottom() - px(1.0));
                }
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }

    /// Le bouton « Personnaliser la colonne ».
    fn customize(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let me = cx.weak_entity();
        div()
            .relative()
            .my(px(-9.0))
            .mr(px(-8.0))
            .child(crate::nav_places::place("nav-customize"))
            .child(
                IconButton::new("nav-customize-button", Icon::SlidersHorizontal)
                    .size(tentacle_gpui_kit::components::ButtonSize::Small)
                    .title(i18n::tr("mue:column.customize"))
                    .on_click(move |_, _, cx| {
                        me.update(cx, |nav, cx| nav.toggle(NavMenu::Editor, cx)).ok();
                    }),
            )
    }
}
