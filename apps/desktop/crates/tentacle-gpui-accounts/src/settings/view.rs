//! Le DESSIN de la page des réglages : le sommaire à gauche, qui reste en place, sa recherche en tête ;
//! le titre à l'affiche, la phrase de la rubrique, ses panneaux. Page étroite : le sommaire passe
//! au-dessus et défile avec le reste.
use std::rc::Rc;

use gpui::{AnyElement, Context, IntoElement, ParentElement, Pixels, Render, SharedString, Styled, Window, div, px};
use tentacle_client::SettingsHere;
use tentacle_gpui_kit::components::{
    SearchField, SettingsShell, ShellSection, TitleSize, error_state, loading_state, skeleton, title,
};
use tentacle_gpui_kit::engine::Loadable;
use tentacle_gpui_kit::{comeback, i18n, page, route, session, t, theme};

use super::extras;
use super::page::SettingsPage;
use super::placement::{Section, place};
use super::rail::section_icons;

const BOTTOM: Pixels = px(110.0);
const RAIL: Pixels = px(230.0);
const GAP: Pixels = px(44.0);
/// Le cadre entier, au plus.
const FRAME: Pixels = px(1120.0);
/// En dessous, le sommaire passe au-dessus.
const STACKED: Pixels = px(860.0);

/// Le cadre des réglages dans cette fenêtre.
fn frame_width(window: &Window) -> Pixels {
    (page::width(window) - page::PAD_LEFT - page::PAD_RIGHT).min(FRAME)
}

fn stacked(window: &Window) -> bool {
    page::width(window) - page::PAD_LEFT - page::PAD_RIGHT < STACKED
}

/// La largeur d'un panneau.
fn panel_width(window: &Window) -> Pixels {
    let frame = frame_width(window);
    if stacked(window) { frame } else { frame - RAIL - GAP }
}

/// Ce qu'un grand panneau laisse à son titre.
pub(crate) fn body_width(window: &Window) -> Pixels {
    panel_width(window) - px(48.0)
}

/// Les panneaux, avant que le compte ait dit ses réglages.
fn panels_to_come(width: Pixels) -> gpui::Div {
    let block = |id: &'static str, height: f32| skeleton(id, width, px(height), theme::RADIUS_LG);
    div()
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(block("settings-wait-a", 320.0))
        .child(block("settings-wait-b", 180.0))
}

impl SettingsPage {
    /// Le sommaire (`SettingsShell` du kit), la recherche en tête.
    fn rail(&self, here: &SettingsHere, sections: &[Section], selected: &str) -> SettingsShell {
        let rows = sections.iter().map(|section| ShellSection {
            id: section.id.clone().into(),
            label: i18n::tr(&format!("settingsWeb:sections.{}.label", section.id)).into(),
            icon: Some(section_icons(&section.id)),
            group: here
                .rail_groups
                .get(&section.id)
                .map(|group| i18n::tr(&format!("settingsWeb:rail.{group}")).into()),
        });
        SettingsShell {
            id: "settings-rail",
            sections: rows.collect(),
            active: Some(selected.to_owned().into()),
            on_select: Rc::new(|id, _, cx| route::replace(format!("/settings/{id}"), cx)),
            header: Some(SearchField::new(&self.query).into_any_element()),
            title: None,
            description: None,
            fluid: false,
        }
    }

    fn head(text: SharedString, phrase: Option<String>, width: Pixels) -> gpui::Div {
        let p = theme::palette();
        div()
            .mb(px(28.0))
            .child(
                title(text, TitleSize::D1)
                    .max_width(width)
                    .lines(2)
                    .color(p.text_primary),
            )
            .children(phrase.map(|phrase| {
                div()
                    .mt(px(12.0))
                    .max_w(px(640.0))
                    .text_size(px(16.0))
                    .line_height(px(24.0))
                    .text_color(p.text_secondary)
                    .child(phrase)
            }))
    }

    /// Ce qui se montre quand le catalogue n'est pas là : l'attente, ou le refus.
    fn waiting(&self) -> AnyElement {
        let body = match self.here.state() {
            Loadable::Failed(refused) => error_state(t!("common:error"), refused).into_any_element(),
            _ => loading_state().into_any_element(),
        };
        div().size_full().pt(page::TOP).child(body).into_any_element()
    }

    /// L'adresse mène-t-elle ailleurs ? Une ancienne rubrique à sa remplaçante, `/settings` à la première.
    fn elsewhere(&self, here: &SettingsHere, sections: &[Section], cx: &gpui::App) -> Option<String> {
        let wanted = self.section.as_deref();
        if let Some(target) = wanted.and_then(|id| here.legacy_paths.get(id)) {
            return Some(target.split('#').next().unwrap_or(target).to_owned());
        }
        if wanted.is_some_and(|id| sections.iter().any(|section| section.id == id)) {
            return None;
        }
        // Sans session, la garde mène à la connexion (un repli croisé figeait la transition).
        session::view(cx)?;
        Some(format!("/settings/{}", here.view.first))
    }
}

/// Ce que l'adresse montre : le catalogue, les rubriques offertes ici, celle qui est ouverte.
struct Shown {
    here: SettingsHere,
    sections: Vec<Section>,
    selected: String,
}

impl SettingsPage {
    fn shown(&self, cx: &gpui::App) -> Option<Shown> {
        let Loadable::Ready(here) = self.here.state() else {
            return None;
        };
        let here = here.clone();
        let mut sections = place(&here.view, &extras::entries());
        // Un invité ne règle rien de la famille : pas de rubrique vide.
        if session::profile_session(cx).is_some_and(|profile| profile.guest) {
            sections.retain(|section| section.id != "family");
        }
        let selected = self.section.clone().unwrap_or_default();
        Some(Shown {
            here,
            sections,
            selected,
        })
    }

    /// Ce qui défile, porté d'un bloc (`carry::pane`) : le titre, la phrase, les panneaux ; étroite, le sommaire
    /// au-dessus.
    pub(super) fn content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(shown) = self.shown(cx) else {
            return div().into_any_element();
        };
        let (sections, selected) = (&shown.sections, &shown.selected);
        let width = panel_width(window);
        let query = self.typed(cx);
        let (head, body) = if query.is_empty() {
            let label = i18n::tr(&format!("settingsWeb:sections.{selected}.label"));
            let intro = i18n::tr(&format!("settingsWeb:sections.{selected}.intro"));
            (
                Self::head(label.into(), Some(intro), width),
                if self.docs.waiting(selected) {
                    panels_to_come(width)
                } else {
                    self.panels(sections, selected, window, cx)
                },
            )
        } else {
            (
                Self::head(t!("settingsWeb:search.title", query = query).into(), None, width),
                self.results(sections, &query, window, cx),
            )
        };
        let content = div().w(width).max_w_full().child(head).child(body);
        let frame = div().pt(page::TOP).pb(BOTTOM);
        if !self.narrow {
            return frame.pl(page::PAD_LEFT + RAIL + GAP).child(content).into_any_element();
        }
        frame
            .pl(page::PAD_LEFT)
            .pr(page::PAD_RIGHT)
            .flex()
            .flex_col()
            .gap(px(20.0))
            .child(self.rail(&shown.here, sections, selected).rail(true))
            .child(content)
            .into_any_element()
    }
}

impl Render for SettingsPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(shown) = self.shown(cx) else {
            return self.waiting();
        };
        if let Some(target) = self.elsewhere(&shown.here, &shown.sections, cx) {
            cx.defer(move |cx| route::replace(target, cx));
            return div().into_any_element();
        }
        if self.section.is_none() {
            return div().into_any_element();
        }
        let selected = &shown.selected;
        comeback::name(i18n::tr(&format!("settingsWeb:sections.{selected}.label")), cx);
        // Là où l'on choisit ses couleurs et ses visages, le thème parle à pleine voix.
        if matches!(selected.as_str(), "appearance" | "family") {
            theme::film::own_theme(cx);
        }
        self.narrow = stacked(window);
        let rail = (!self.narrow).then(|| {
            div()
                .absolute()
                .left(page::PAD_LEFT)
                .top(page::TOP)
                .w(RAIL)
                .child(self.rail(&shown.here, &shown.sections, selected).rail(false))
        });
        div()
            .size_full()
            .relative()
            .child(self.pane.element())
            .children(rail)
            .into_any_element()
    }
}
