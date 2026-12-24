//! Le MILIEU de la colonne : la navigation, les bibliothèques et les extensions dans l'ordre de
//! l'utilisateur, puis « Autres » — ce qu'il en a retiré reste à deux clics. Il défile seul : à la
//! taille minimale de la fenêtre, tout reste atteignable. Trente bibliothèques se replient à ce qui tient (`fold.rs`),
//! la page ouverte est toujours à l'écran, et les EXTENSIONS aussi : au pied du milieu, ce qui défile passe au-dessus
//! d'elles.
use gpui::{AnyElement, App, Context, Div, SharedString, canvas, div, prelude::*, px};
use tentacle_gpui_kit::column::{self, ColumnEntry};
use tentacle_gpui_kit::icons::Icon;
use tentacle_gpui_kit::{bar, connectivity, i18n, route};

use super::own::Lists;
use super::parts::{fold_line, section_action, tally, warming};
use super::row::{caption, height, row};
use super::state::dense;
use super::{Column, fold};

/// L'écart de deux lignes, et un intertitre (repliée : un filet).
const GAP: f32 = 2.0;
const CAPTION: f32 = 14.0 + 18.0 + 5.0;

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

/// La place d'un intertitre, ou d'un filet, écart compris.
fn cap_room(thin: bool) -> f32 {
    GAP + match (thin, dense()) {
        (false, _) => CAPTION,
        (true, true) => 9.0,
        (true, false) => 19.0,
    }
}

/// Une section se nomme pour la mémoire de l'appareil : celle qui se replie.
fn name_of(title: &str, libraries: &str) -> &'static str {
    if title == libraries { LIBRARIES } else { PAGES }
}

const LIBRARIES: &str = "libraries";
const PAGES: &str = "extensions";

impl Column {
    pub(super) fn middle(&mut self, thin: bool, tall: f32, cx: &mut Context<Self>) -> Div {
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
        // La page courante est rangée sous « Autres » : il reste ouvert, elle s'y voit.
        let others_open = self.others || lists.others.iter().any(on);
        // CE QUI TIENT : la hauteur du milieu, moins tout ce qui n'est ni une bibliothèque ni une extension.
        let named = |section: &column::ColumnSection| {
            let title = section.title.as_deref().filter(|_| ours)?;
            Some(name_of(title, &libraries))
        };
        let count = |name: &str| {
            let one = lists.sections.iter().find(|section| named(section) == Some(name));
            one.map_or(0, |section| section.entries.len())
        };
        let mut around = 0.0;
        for (index, section) in lists.sections.iter().enumerate() {
            if section.title.is_some() || (ours && index > 0) {
                around += cap_room(thin);
            }
            if named(section).is_none() {
                around += section.entries.len() as f32 * (height() + GAP);
            }
        }
        let more = usize::from(!lists.others.is_empty()) + usize::from(customizable && !button);
        around += more as f32 * (height() + GAP);
        let lines = ((tall - self.around.get() + GAP - around) / (height() + GAP)).max(0.0) as usize;
        let shares = fold::shares(count(LIBRARIES), count(PAGES), lines);
        // Les extensions closent la colonne : elles y restent, et ce qui précède défile au-dessus d'elles. Dépliées par
        // la main (ou « Autres »), elles défilent avec le reste.
        let held = lists.sections.len().checked_sub(1).filter(|last| {
            let pages = named(&lists.sections[*last]) == Some(PAGES);
            pages && *last > 0 && !others_open && !(shares.1.is_some() && fold::unfolded(PAGES, cx))
        });
        let mut out: Vec<AnyElement> = Vec::new();
        let mut foot: Vec<AnyElement> = Vec::new();
        // Le rang de la ligne allumée, parmi ce qui défile.
        let mut lit_at = None;
        for (index, section) in lists.sections.iter().enumerate() {
            let holds = held == Some(index);
            let out = if holds { &mut foot } else { &mut out };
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
            let name = named(section);
            let first = name.and_then(|name| if name == LIBRARIES { shares.0 } else { shares.1 });
            let unfolded = first.is_some() && name.is_some_and(|name| fold::unfolded(name, cx));
            let seen = fold::seen(entries.len(), first, entries.iter().position(on), unfolded);
            for at in &seen {
                let lit = on(&entries[*at]) && !holds;
                lit_at = lit.then_some(out.len()).or(lit_at);
                out.push(line(&entries[*at]).into_any_element());
            }
            if let (Some(name), Some(_)) = (name, first) {
                out.push(fold_line(name, entries.len() - seen.len(), unfolded, thin, cx).into_any_element());
            }
        }
        // « Personnaliser » défile avec ce qu'on range ; « Autres », après des extensions qui restent, reste avec elles.
        if customizable && !button && held.is_some() {
            out.push(self.customize_line(thin, cx).into_any_element());
        }
        let end = if held.is_some() { &mut foot } else { &mut out };
        if !lists.others.is_empty() {
            let glyph = if others_open { Icon::CaretDown } else { Icon::CaretRight };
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
            end.push(others.into_any_element());
            for entry in lists.others.iter().filter(|_| others_open) {
                lit_at = on(entry).then_some(end.len()).or(lit_at);
                end.push(line(entry).into_any_element());
            }
        }
        if customizable && !button && held.is_none() {
            end.push(self.customize_line(thin, cx).into_any_element());
        }
        // Une autre page s'ouvre, la place change : sa ligne vient à l'écran, une fois ; ensuite, la main fait
        // ce qu'elle veut.
        let (room, resized) = self.room.get();
        self.room.set((room, false));
        if resized || self.revealed != lit {
            if let Some(at) = lit_at {
                self.scroll.scroll_to_item(at);
            }
            self.revealed = lit;
        }
        let out = div()
            .id("column-middle")
            .w_full()
            .min_h_0()
            .flex()
            .flex_col()
            .gap(px(GAP))
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .children(out);
        // Sa hauteur est celle de ses lignes ; elle cède ce qui manque, et défile.
        let rows = div()
            .relative()
            .min_h_0()
            .flex()
            .flex_col()
            .child(out)
            .child(self.edges(!(thin && held.is_some())));
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .gap(px(GAP))
            .child(self.measure(tall, cx))
            .child(rows)
            .children((!foot.is_empty()).then(|| div().flex_none().flex().flex_col().gap(px(GAP)).children(foot)))
    }

    /// Ce que la tête et le pied prennent de la fenêtre, relevé à la mise en place : le repli en dépend.
    fn measure(&self, tall: f32, cx: &mut Context<Self>) -> gpui::Canvas<()> {
        let (around, room, me) = (self.around.clone(), self.room.clone(), cx.weak_entity());
        canvas(
            move |bounds, _, cx| {
                let height = f32::from(bounds.size.height);
                let now = tall - height;
                let resized = (room.get().0 - height).abs() > 0.5;
                if resized {
                    room.set((height, true));
                }
                if (around.replace(now) - now).abs() > 0.5 || resized {
                    cx.defer(move |cx| {
                        let _ = me.update(cx, |_, cx| cx.notify());
                    });
                }
            },
            |_, _, _, _| {},
        )
        .absolute()
        .size_full()
    }
}
