//! Le CADRE des réglages et de l'administration (`.set` de la « Mue ») : un rail de rubriques à gauche
//! (230, une tête facultative — la recherche des réglages —, puis les rubriques sous leur intertitre),
//! et le panneau de la rubrique ouverte : son titre à l'affiche, sa phrase, son contenu.
//!
//! ```ignore
//! SettingsShell {
//!     id: "settings", sections, active: Some("playback".into()),
//!     on_select: Rc::new(|id, _, cx| route::replace(format!("/settings/{id}"), cx)),
//!     header: Some(recherche.into_any_element()),
//!     title: Some(t!("…").into()), description: Some(t!("…").into()), fluid: false,
//! }.render(contenu, window)
//! ```
//! Page étroite (la fenêtre à sa taille minimale) : le rail passe AU-DESSUS, ses rubriques à la suite,
//! sans intertitres. ⚠️ Le rail ne colle pas en haut au défilement (GPUI n'a pas de position
//! collante) : faire défiler le panneau seul, ou les deux.
use std::rc::Rc;

use gpui::{AnyElement, App, Div, ElementId, SharedString, Stateful, Window, div, prelude::*, px};

use super::{TitleSize, cap, title};
use crate::{Icon, icon, page, theme};

/// Une rubrique du rail.
#[derive(Clone)]
pub struct ShellSection {
    pub id: SharedString,
    pub label: SharedString,
    /// L'icône au repos et celle de la rubrique OUVERTE (pleine).
    pub icon: Option<(Icon, Icon)>,
    /// Les rubriques CONSÉCUTIVES d'un même groupe partagent son intertitre ; sans groupe, pas
    /// d'intertitre.
    pub group: Option<SharedString>,
}

type Select = Rc<dyn Fn(&str, &mut Window, &mut App)>;

/// Le cadre : `id` nomme ses éléments ; `header` (la recherche) passe en tête du rail ; `title` et
/// `description` en tête du panneau ; `fluid` : le cadre s'élargit à 1 280 (l'administration) au lieu
/// de 1 120.
pub struct SettingsShell {
    pub id: &'static str,
    pub sections: Vec<ShellSection>,
    pub active: Option<SharedString>,
    pub on_select: Select,
    pub header: Option<AnyElement>,
    pub title: Option<SharedString>,
    pub description: Option<SharedString>,
    pub fluid: bool,
}

/// La page est trop étroite pour deux colonnes en dessous de cette largeur.
const STACKED: f32 = 860.0;
const RAIL: f32 = 230.0;
const GAP: f32 = 44.0;
/// La tête du rail, page étroite.
const TIGHT_HEADER: f32 = 200.0;

/// Une rubrique (`.nav`, 40 de haut). `tight` : à sa largeur, dans une rangée.
fn row(shell_id: &'static str, section: &ShellSection, active: bool, tight: bool, on_select: Select) -> Stateful<Div> {
    let p = theme::palette();
    let id = section.id.clone();
    let name: SharedString = format!("{shell_id}-{}", section.id).into();
    let line = div()
        .id(ElementId::Name(name.clone()))
        .tab_index(0)
        .focus_visible(|style| style.shadow(crate::focus::ring_shadow()))
        .relative()
        .children(crate::bench::probe(name.to_string()))
        .flex()
        .flex_none()
        .when(!tight, |row| row.w_full())
        .h(px(40.0))
        .items_center()
        .gap(px(11.0))
        .rounded(px(11.0))
        .px(px(10.0))
        .text_size(px(14.0))
        .line_height(px(20.0))
        .cursor_pointer()
        .map(|row| {
            if active {
                row.bg(theme::nav_current())
                    .font_weight(theme::WEIGHT_650)
                    .text_color(p.text_primary)
            } else {
                row.font_weight(theme::WEIGHT_MEDIUM)
                    .text_color(p.text_secondary)
                    .hover(move |style| style.bg(p.fill_subtle).text_color(p.text_primary))
            }
        })
        .children(section.icon.map(|(rest, open)| {
            let (glyph, ink) = if active {
                (open, p.accent)
            } else {
                (rest, p.text_secondary)
            };
            icon(glyph, px(19.0), ink)
        }))
        .child(div().min_w_0().truncate().child(section.label.clone()));
    crate::route::on_press(line, move |window, cx| on_select(&id, window, cx))
}

impl SettingsShell {
    fn lines(&self, tight: bool) -> impl Iterator<Item = (Option<SharedString>, Stateful<Div>)> + '_ {
        let mut last: Option<SharedString> = None;
        self.sections.iter().map(move |section| {
            // L'intertitre ne se dit qu'au premier du groupe.
            let opens = section.group.clone().filter(|group| last.as_ref() != Some(group));
            last.clone_from(&section.group);
            let active = self.active.as_ref() == Some(&section.id);
            (opens, row(self.id, section, active, tight, self.on_select.clone()))
        })
    }

    /// Le rail seul. `stacked` : au-dessus du panneau, ses rubriques à la suite.
    pub fn rail(&mut self, stacked: bool) -> Div {
        let header = self.header.take();
        if stacked {
            // La tête (« Un réglage ») est la première de la rangée, pas une ligne à elle.
            let header = header.map(|header| {
                div()
                    .relative()
                    .flex_none()
                    .w(px(TIGHT_HEADER))
                    .mr(px(4.0))
                    .child(header)
            });
            let rows = self.lines(true).map(|(_, row)| row).collect::<Vec<_>>();
            return div()
                .w_full()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(4.0))
                .children(header)
                .children(rows);
        }
        let header = header.map(|header| div().relative().mb(px(14.0)).child(header));
        let mut rail = div()
            .w(px(RAIL))
            .flex_none()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .children(header);
        for (index, (group, row)) in self.lines(false).enumerate() {
            let label = group.map(|name| {
                cap(name)
                    .px(px(10.0))
                    .pt(px(if index == 0 { 0.0 } else { 14.0 }))
                    .pb(px(5.0))
            });
            rail = rail.children(label).child(row);
        }
        rail
    }

    /// Le cadre entier : le rail, puis le panneau (titre, phrase, contenu).
    pub fn render(mut self, content: impl IntoElement, window: &Window) -> Div {
        let p = theme::palette();
        let page = page::width(window) - theme::ROW_GUTTER_DESKTOP * 2.0;
        let stacked = page < px(STACKED);
        let room = page.min(px(if self.fluid { 1280.0 } else { 1120.0 }));
        let panel = if stacked { room } else { room - px(RAIL + GAP) };
        let head = self.title.clone().map(|text| {
            div()
                .mb(px(26.0))
                .child(
                    title(text, TitleSize::D1)
                        .max_width(panel)
                        .lines(2)
                        .color(p.text_primary),
                )
                .children(self.description.clone().map(|description| {
                    div()
                        .mt(px(12.0))
                        .max_w(px(640.0))
                        .text_size(px(16.0))
                        .line_height(px(24.0))
                        .text_color(p.text_secondary)
                        .child(description)
                }))
        });
        div()
            .flex()
            .when(stacked, |frame| frame.flex_col().gap(px(20.0)))
            .when(!stacked, |frame| frame.gap(px(GAP)))
            .w_full()
            .px(theme::ROW_GUTTER_DESKTOP)
            .child(self.rail(stacked))
            .child(
                div()
                    .w(panel)
                    .max_w_full()
                    .min_w_0()
                    .pb(px(64.0))
                    .children(head)
                    .child(content),
            )
    }
}
