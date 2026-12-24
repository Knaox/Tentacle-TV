//! Le MILIEU de la colonne : la navigation, les bibliothèques et les extensions dans l'ordre de
//! l'utilisateur, puis « Autres » — ce qu'il en a retiré reste à deux clics. Il défile seul : à la
//! taille minimale de la fenêtre, tout reste atteignable. Trente bibliothèques se replient (`fold.rs`), et la
//! page ouverte est toujours à l'écran.
use gpui::{
    AnyElement, App, Bounds, Context, Div, SharedString, Stateful, canvas, div, fill, point, prelude::*, px, size,
};
use serde_json::json;
use tentacle_gpui_kit::column::{self, ColumnEntry, SectionAction};
use tentacle_gpui_kit::components::IconButton;
use tentacle_gpui_kit::icons::Icon;
use tentacle_gpui_kit::{bar, connectivity, i18n, route, theme};

use super::own::Lists;
use super::row::{caption, row};
use super::{Column, fold};
use crate::nav_menu::NavMenu;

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

/// La ligne qui déplie une section longue, ou la replie (`fold.rs`).
fn fold_line(name: &'static str, left: usize, unfolded: bool, thin: bool, cx: &mut Context<Column>) -> Stateful<Div> {
    let (glyph, label) = if unfolded {
        (Icon::CaretUp, i18n::tr("mue:column.less"))
    } else {
        let count = [("count", left.to_string())];
        (Icon::CaretDown, i18n::tr_with("mue:column.more", &count))
    };
    let id = SharedString::from(format!("nav-fold-{name}"));
    row(id, glyph, label.into(), false, thin).on_click(cx.listener(move |_, _, _, cx| {
        fold::toggle(name, cx);
        cx.notify();
    }))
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
    pub(super) fn middle(&mut self, thin: bool, tall: f32, cx: &mut Context<Self>) -> Div {
        let first = fold::first(tall);
        let path = route::current(cx).path;
        let offline = connectivity::offline(cx);
        let zone = column::sections(&path, cx);
        let ours = zone.is_none();
        let lists = zone.map_or_else(
            || self.own(offline, cx),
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
            let line = row(entry.key.clone(), glyph, entry.label.clone(), is_on, thin);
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
        // « Personnaliser » vit au bout de l'intertitre des bibliothèques ; sans lui (colonne repliée, ordre
        // qui mêle les genres, bibliothèques toutes retirées), il a sa ligne, au bas de la liste.
        let libraries = i18n::tr("nav:libraries");
        let holder = lists
            .sections
            .iter()
            .position(|section| section.title.as_deref() == Some(libraries.as_str()));
        let button = customizable && !thin && holder.is_some();
        let mut out: Vec<AnyElement> = Vec::new();
        // Le rang de la ligne allumée, parmi ce qui est posé.
        let mut lit_at = None;
        for (index, section) in lists.sections.iter().enumerate() {
            // Des places rangées sous un groupe titré : un filet, elles ne sont pas des siennes.
            if ours && index > 0 && section.title.is_none() {
                out.extend(caption(Some(SharedString::default()), true).map(IntoElement::into_any_element));
            }
            let title = caption(section.title.clone(), thin)
                .map(|title| title.when(button && holder == Some(index), |title| title.child(self.customize(cx))))
                .map(|title| title.children(section.action.clone().filter(|_| !thin).map(section_action)));
            out.extend(title.map(IntoElement::into_any_element));
            let entries = &section.entries;
            // Une liste d'un seul tenant, ou celle d'une zone, se montre entière : elle défile.
            let name = section
                .title
                .as_ref()
                .filter(|_| ours)
                .map(|title| if *title == libraries { "libraries" } else { "extensions" });
            let folded = name.and_then(|name| {
                let unfolded = fold::unfolded(name, cx);
                let seen = fold::seen(entries.len(), first, entries.iter().position(on), unfolded)?;
                Some((seen, unfolded, name))
            });
            let seen = (folded.as_ref()).map_or_else(|| (0..entries.len()).collect(), |(seen, ..)| seen.clone());
            for at in &seen {
                lit_at = on(&entries[*at]).then_some(out.len()).or(lit_at);
                out.push(line(&entries[*at]).into_any_element());
            }
            if let Some((_, unfolded, name)) = folded {
                out.push(fold_line(name, entries.len() - seen.len(), unfolded, thin, cx).into_any_element());
            }
        }
        if !lists.others.is_empty() {
            // La page courante est rangée là : « Autres » reste ouvert, elle s'y voit.
            let unfolded = self.others || lists.others.iter().any(on);
            let glyph = if unfolded { Icon::CaretDown } else { Icon::CaretRight };
            let others = row(
                "nav-more".into(),
                glyph,
                SharedString::from(i18n::tr("mue:column.others")),
                false,
                thin,
            )
            .on_click(cx.listener(|nav, _, _, cx| {
                nav.others = !nav.others;
                cx.notify();
            }));
            out.push(others.into_any_element());
            for entry in lists.others.iter().filter(|_| unfolded) {
                lit_at = on(entry).then_some(out.len()).or(lit_at);
                out.push(line(entry).into_any_element());
            }
        }
        if customizable && !button {
            out.push(self.customize_line(thin, cx).into_any_element());
        }
        // Une autre page s'ouvre : sa ligne vient à l'écran, une fois ; ensuite, la main fait ce qu'elle veut.
        if self.revealed != lit {
            if let Some(at) = lit_at {
                self.scroll.scroll_to_item(at);
            }
            self.revealed = lit;
        }
        let out = div()
            .id("column-middle")
            .size_full()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .children(out);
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

    /// « Personnaliser », en ligne.
    fn customize_line(&self, thin: bool, cx: &mut Context<Self>) -> Stateful<Div> {
        let label = i18n::tr("mue:column.arrange").into();
        row("nav-customize".into(), Icon::SlidersHorizontal, label, false, thin)
            .on_click(cx.listener(|nav, _, _, cx| nav.toggle(NavMenu::Editor, cx)))
    }

    /// Le bouton « Personnaliser la colonne ».
    fn customize(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let me = cx.weak_entity();
        // Panneau ouvert, sa bulle se poserait sur le titre du panneau.
        let open = self.open == Some(NavMenu::Editor);
        let hint = if open {
            String::new()
        } else {
            i18n::tr("mue:column.customize")
        };
        div()
            .relative()
            .my(px(-9.0))
            .mr(px(-8.0))
            .child(crate::nav_places::place("nav-customize"))
            .child(
                IconButton::new("nav-customize-button", Icon::SlidersHorizontal)
                    .size(tentacle_gpui_kit::components::ButtonSize::Small)
                    .title(hint)
                    .on(open)
                    .on_click(move |_, _, cx| {
                        me.update(cx, |nav, cx| nav.toggle(NavMenu::Editor, cx)).ok();
                    }),
            )
    }
}
