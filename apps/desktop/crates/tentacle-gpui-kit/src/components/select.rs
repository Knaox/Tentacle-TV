//! Le SÉLECTEUR commun (`select.field` : « Trier par », la catégorie d'un ticket, l'unité d'une
//! durée) : l'habit du champ (40 de haut, 0 × 14, rayon md, `--fill-subtle`, liseré
//! `--border-subtle`), le choix courant et le chevron ; un appui ouvre le MENU ANCRÉ dessous (le
//! menu commun, la coche sur le choix courant), un appui ailleurs le referme.
//!
//! ```ignore
//! Select::new("ticket-category", "bug")
//!     .option("bug", t!("tickets:bug"))
//!     .option("idea", t!("tickets:idea"))
//!     .on_select(|key, window, cx| …)
//! ```
//! Clavier : Tab atteint le champ ; Entrée, Espace, ↓ ou ↑ ouvrent ; le focus entre sur le choix
//! courant, ↑ ↓ bouclent, Début / Fin, Entrée choisit, Échap referme — le focus revient au champ.
//! Écart : le menu n'a pas la largeur du champ (220 au moins).
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{
    App, ElementId, FocusHandle, IntoElement, KeyDownEvent, RenderOnce, SharedString, Window, div, prelude::*, px,
};

use super::{MenuItem, dropdown, menu};
use crate::icons::{Icon, icon};
use crate::theme;

type OnSelect = Rc<dyn Fn(&str, &mut Window, &mut App)>;

/// Ouvert ou non ; et quand un appui AILLEURS l'a refermé — l'appui sur le champ lui-même referme
/// d'abord (appui hors du menu), puis son clic rouvrirait : il est ignoré juste après.
#[derive(Default)]
struct Held {
    open: bool,
    closed_at: Option<Instant>,
    /// Le focus est entré dans le menu de CETTE ouverture (sur le choix courant).
    entered: bool,
}

const REOPEN_GUARD: Duration = Duration::from_millis(300);

#[derive(IntoElement)]
pub struct Select {
    id: ElementId,
    selected: SharedString,
    options: Vec<(SharedString, SharedString)>,
    disabled: bool,
    on_select: Option<OnSelect>,
    /// La PASTILLE d'une rangée d'outils (le tri d'un catalogue dans CEF) : à sa largeur, arrondie.
    pill: bool,
    /// L'icône de tête d'une pastille (« ↓↑ Popularité » du catalogue de CEF).
    lead: Option<Icon>,
}

impl Select {
    pub fn new(id: impl Into<ElementId>, selected: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            selected: selected.into(),
            options: Vec::new(),
            disabled: false,
            on_select: None,
            pill: false,
            lead: None,
        }
    }

    /// Un choix : sa clé (rendue à `on_select`) et son libellé.
    pub fn option(mut self, key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        self.options.push((key.into(), label.into()));
        self
    }

    /// La pastille d'une rangée d'outils : à sa largeur, arrondie, le choix en demi-gras.
    pub fn pill(mut self) -> Self {
        self.pill = true;
        self
    }

    /// L'icône de tête, avant le choix courant (16, encre tertiaire).
    pub fn icon(mut self, icon: Icon) -> Self {
        self.lead = Some(icon);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_select(mut self, on_select: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(on_select));
        self
    }
}

impl RenderOnce for Select {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = theme::palette();
        let open_state = window.use_keyed_state(self.id.clone(), cx, |_, _| Held::default());
        let open = open_state.read(cx).open && !self.disabled;
        let current = self
            .options
            .iter()
            .find(|(key, _)| *key == self.selected)
            .map(|(_, label)| label.clone())
            .unwrap_or_default();
        let toggle = open_state.clone();
        let id = self.id.clone();
        let trigger_focus = (!self.disabled).then(|| crate::focus::handle(format!("{id}-trigger"), window, cx));
        // `.field:focus` : le liseré d'accent de 1,5 et le halo à 0,22 — ouvert, ou focalisé.
        let lit = open || trigger_focus.as_ref().is_some_and(|focus| focus.is_focused(window));
        let mut edge = vec![theme::ShadowLayer {
            x: 0.0,
            y: 0.0,
            blur: 0.0,
            spread: if lit { 1.5 } else { 1.0 },
            color: if lit { p.accent } else { p.border_subtle },
            inset: true,
        }];
        if lit {
            edge.push(theme::ShadowLayer {
                x: 0.0,
                y: 0.0,
                blur: 0.0,
                spread: 3.0,
                color: gpui::Rgba { a: 0.22, ..p.accent },
                inset: false,
            });
        }
        let arrow_open = open_state.clone();
        let pill = self.pill;
        let trigger = div()
            .id(ElementId::Name(format!("{id}-trigger").into()))
            .when(!pill, |trigger| trigger.w_full())
            .when(pill, |trigger| {
                trigger.rounded(theme::RADIUS_PILL).font_weight(theme::WEIGHT_SEMIBOLD)
            })
            .h(px(40.0))
            .px(px(14.0))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .when(!pill, |trigger| trigger.rounded(theme::RADIUS_MD))
            .bg(p.fill_subtle)
            .shadow(theme::box_shadow(&edge))
            .text_size(px(14.0))
            .text_color(if pill { p.text_secondary } else { p.text_primary })
            .when(self.disabled, |trigger| trigger.opacity(0.5))
            .when_some(trigger_focus.clone(), |trigger, focus| trigger.track_focus(&focus))
            .when(!self.disabled, |trigger| {
                trigger
                    .cursor_pointer()
                    .on_click(move |_, _, cx| {
                        toggle.update(cx, |held, cx| {
                            let just_closed = held.closed_at.is_some_and(|at| at.elapsed() < REOPEN_GUARD);
                            if held.open || !just_closed {
                                held.open = !held.open;
                            }
                            cx.notify();
                        })
                    })
                    // ↓ ou ↑ ouvrent aussi le menu (Entrée et Espace : le clic clavier).
                    .on_key_down(move |event: &KeyDownEvent, _, cx| {
                        if matches!(event.keystroke.key.as_str(), "down" | "up") {
                            cx.stop_propagation();
                            arrow_open.update(cx, |held, cx| {
                                held.open = true;
                                cx.notify();
                            });
                        }
                    })
            })
            .children(self.lead.map(|lead| icon(lead, px(16.0), p.text_tertiary).flex_none()))
            .child(div().min_w_0().truncate().child(current))
            .child(icon(Icon::CaretDown, px(16.0), p.text_tertiary).flex_none());
        let count = self.options.len();
        let handles: Vec<FocusHandle> = (0..count)
            .map(|index| crate::focus::handle(format!("{id}-option-{index}"), window, cx))
            .collect();
        let chosen_at = self
            .options
            .iter()
            .position(|(key, _)| *key == self.selected)
            .unwrap_or(0);
        // À l'ouverture, le focus entre sur le choix courant ; fermé, il est rendu au champ.
        let entered = open_state.read(cx).entered;
        if open
            && !entered
            && let Some(target) = handles.get(chosen_at)
        {
            window.focus(target, cx);
            open_state.update(cx, |held, _| held.entered = true);
        } else if !open && entered {
            open_state.update(cx, |held, _| held.entered = false);
        }
        let items: Vec<MenuItem> = self
            .options
            .into_iter()
            .zip(handles.iter().cloned())
            .enumerate()
            .map(|(index, ((key, label), focus))| {
                let chosen = key == self.selected;
                let (close, select, back) = (open_state.clone(), self.on_select.clone(), trigger_focus.clone());
                MenuItem::new(
                    ElementId::NamedInteger(format!("{id}-option").into(), index as u64),
                    label,
                )
                .checked(chosen)
                .focus(focus)
                .on_click(move |_, window, cx| {
                    close.update(cx, |held, cx| {
                        held.open = false;
                        cx.notify();
                    });
                    if let Some(back) = &back {
                        window.focus(back, cx);
                    }
                    if let Some(select) = &select {
                        select(&key, window, cx);
                    }
                })
            })
            .collect();
        let (close, escape) = (open_state.clone(), open_state);
        let arrows = crate::focus::menu_keys(handles);
        let list = menu()
            .children(items)
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" {
                    cx.stop_propagation();
                    escape.update(cx, |held, cx| {
                        held.open = false;
                        cx.notify();
                    });
                    if let Some(back) = &trigger_focus {
                        window.focus(back, cx);
                    }
                    return;
                }
                arrows(event, window, cx);
            });
        dropdown(
            ElementId::Name(format!("{id}-menu").into()),
            open,
            trigger,
            list,
            move |_, _, cx| {
                close.update(cx, |held, cx| {
                    held.open = false;
                    held.closed_at = Some(Instant::now());
                    cx.notify();
                })
            },
        )
        .when(!pill, |select| select.w_full())
    }
}
