//! Le CADRE des réglages et de l'administration (`packages/ui/src/settings/SettingsShell.tsx`) : un
//! rail de 240 à gauche (une tête facultative — la recherche des réglages —, puis les rubriques
//! rangées par groupe sous un intertitre), et le panneau de la rubrique ouverte (son titre, sa
//! phrase, son contenu). Deux zones s'en servent : `comptes` (Réglages) et `ensemble`
//! (Administration).
//!
//! Mesures de la référence : `mx-auto flex gap-6 px-8 max-w-6xl` ; rail `w-60` ; intertitre 11 / 600
//! en capitales, tertiaire, `px-3 mb-2` ; rubrique `px-3 py-2 gap-2.5 rounded-lg text-sm`, 2 entre
//! deux, 24 entre deux groupes ; active : `bg-fill-soft`, 600, encre primaire, icône à l'accent ;
//! sinon 500, secondaire, survol `bg-fill-subtle`. Écart : le rail ne colle pas en haut au
//! défilement (`md:sticky` : GPUI n'a pas de position collante).
use std::rc::Rc;

use gpui::{AnyElement, App, Div, ElementId, FontWeight, SharedString, Window, div, prelude::*, px};

use crate::theme::{self, TextScaleExt};
use crate::{Icon, icon};

/// Une rubrique du rail.
#[derive(Clone)]
pub struct ShellSection {
    pub id: SharedString,
    pub label: SharedString,
    /// L'icône au repos et celle de la rubrique OUVERTE (la référence passe au plein).
    pub icon: Option<(Icon, Icon)>,
    /// Les rubriques CONSÉCUTIVES d'un même groupe partagent son intertitre ; sans groupe, pas
    /// d'intertitre.
    pub group: Option<SharedString>,
}

type Select = Rc<dyn Fn(&str, &mut Window, &mut App)>;

/// Le cadre : `id` nomme ses éléments ; `header` (la recherche) passe en tête du rail ; `title` et
/// `description` en tête du panneau ; `fluid` : le panneau n'est pas borné à 1 152.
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

fn row(shell_id: &'static str, section: &ShellSection, active: bool, on_select: Select) -> impl IntoElement {
    let p = theme::palette();
    let id = section.id.clone();
    div()
        .id(ElementId::Name(format!("{shell_id}-{}", section.id).into()))
        .flex()
        .w_full()
        .items_center()
        .gap(px(10.0))
        .rounded(theme::RADIUS_LG)
        .px(px(12.0))
        .py(px(8.0))
        .text_size(px(14.0))
        .line_height(px(20.0))
        .cursor_pointer()
        .map(|item| {
            if active {
                item.bg(p.fill_soft)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text_primary)
            } else {
                item.font_weight(FontWeight::MEDIUM)
                    .text_color(p.text_secondary)
                    .hover(move |style| style.bg(p.fill_subtle).text_color(p.text_primary))
            }
        })
        .children(section.icon.map(|(rest, open)| {
            let (glyph, ink) = if active {
                (open, p.accent)
            } else {
                (rest, p.text_tertiary)
            };
            div()
                .flex()
                .w(px(18.0))
                .flex_none()
                .justify_center()
                .child(icon(glyph, px(17.0), ink))
        }))
        .child(div().truncate().child(section.label.clone()))
        .on_click(move |_, window, cx| on_select(&id, window, cx))
}

impl SettingsShell {
    /// Le rail seul (`nav.lgc-sidebar`), 240 de large.
    pub fn rail(&mut self) -> Div {
        let p = theme::palette();
        let mut rail = div().w(px(240.0)).flex_none().children(
            self.header
                .take()
                .map(|header| div().relative().mb(px(16.0)).child(header)),
        );
        let mut index = 0;
        let mut first = true;
        while index < self.sections.len() {
            let group = self.sections[index].group.clone();
            let end = self.sections[index..]
                .iter()
                .position(|section| section.group != group)
                .map_or(self.sections.len(), |offset| index + offset);
            let label = group.map(|name| {
                div()
                    .mb(px(8.0))
                    .px(px(12.0))
                    .text_size(px(11.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text_tertiary)
                    .child(name.to_uppercase())
            });
            let items = self.sections[index..end].iter().map(|section| {
                let active = self.active.as_ref() == Some(&section.id);
                row(self.id, section, active, self.on_select.clone())
            });
            rail = rail.child(
                div()
                    .when(!first, |block| block.mt(px(24.0)))
                    .children(label)
                    .child(div().flex().flex_col().gap(px(2.0)).children(items)),
            );
            first = false;
            index = end;
        }
        rail
    }

    /// Le cadre entier : le rail, puis le panneau (titre, phrase, contenu).
    pub fn render(mut self, content: impl IntoElement) -> Div {
        let p = theme::palette();
        let head = self.title.clone().map(|title| {
            div()
                .mb(px(20.0))
                .child(
                    div()
                        .text_scale(theme::HEADING_1)
                        .text_color(p.text_primary)
                        .child(title),
                )
                .children(self.description.clone().map(|description| {
                    div()
                        .mt(px(4.0))
                        .text_size(px(14.0))
                        .line_height(px(20.0))
                        .text_color(p.text_tertiary)
                        .child(description)
                }))
        });
        let fluid = self.fluid;
        div()
            .mx_auto()
            .flex()
            .w_full()
            .gap(px(24.0))
            .px(px(32.0))
            .when(!fluid, |frame| frame.max_w(px(1152.0)))
            .child(self.rail())
            .child(div().min_w_0().flex_1().pb(px(64.0)).children(head).child(content))
    }
}
