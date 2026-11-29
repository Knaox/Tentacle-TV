//! Le CHAMP À LOUPE d'une page (`ScopedSearchField.tsx`) : le champ en pilule (`.field.field-pill`,
//! 40 de haut, `--surface-2`), la loupe de 16 à 14 du bord (tertiaire ; primaire dès qu'on tape ou
//! que le champ a le focus), le texte, puis — une recherche en cours — le compte des titres trouvés
//! (« 12 titres », 12 tertiaire) ou l'anneau d'attente, et la CROIX qui vide (bouton à icône petit).
//! Échap vide le champ ; vide, il rend le focus.
//!
//! ```ignore
//! let query = cx.new(|cx| InputState::new(window, cx).placeholder(t!("admin:searchUsers")));
//! cx.subscribe(&query, |this, _, event: &InputEvent, cx| if let InputEvent::Change = event { … });
//! SearchField::new(&query).result_count(Some(12)).busy(false)
//! ```
//! Vider (croix, Échap) annonce `InputEvent::Change` comme une frappe.
use gpui::{App, Entity, Focusable, IntoElement, KeyDownEvent, RenderOnce, Window, div, prelude::*, px};
use gpui_base::input::{InputEvent, InputState};

use super::{ButtonSize, FieldLook, IconButton};
use crate::icons::{Icon, icon};
use crate::{i18n, theme};

#[derive(IntoElement)]
pub struct SearchField {
    state: Entity<InputState>,
    result_count: Option<usize>,
    busy: bool,
    look: Option<FieldLook>,
    /// Le GRAND champ d'un hub (`h-14 text-base`, loupe de 20) : 56 au lieu de 40.
    large: bool,
    /// ⌘K vient ici plutôt qu'à la recherche globale, sur la page qui l'affiche (`page_search`).
    hotkey: bool,
}

impl SearchField {
    pub fn new(state: &Entity<InputState>) -> Self {
        Self {
            state: state.clone(),
            result_count: None,
            busy: false,
            look: None,
            large: false,
            hotkey: false,
        }
    }

    /// Le grand champ d'un hub (56 de haut, texte 16, loupe de 20).
    pub fn large(mut self) -> Self {
        self.large = true;
        self
    }

    /// ⌘K place le curseur ICI, texte choisi, sur la page qui affiche le champ (`useSearchHotkey` du hub
    /// d'une extension) ; sans lui, ⌘K ouvre la recherche globale.
    pub fn claims_hotkey(mut self) -> Self {
        self.hotkey = true;
        self
    }

    /// D'autres couleurs que celles du thème (la recherche des pays, le chat).
    pub fn look(mut self, look: FieldLook) -> Self {
        self.look = Some(look);
        self
    }

    /// Les titres trouvés pour la recherche en cours (`None` : rien à dire).
    pub fn result_count(mut self, count: Option<usize>) -> Self {
        self.result_count = count;
        self
    }

    /// Une recherche est en route : l'anneau d'attente à la place du compte.
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }
}

/// Vide le champ et l'annonce (comme une frappe).
fn clear(state: &Entity<InputState>, window: &mut Window, cx: &mut App) {
    state.update(cx, |state, cx| {
        state.set_value("", window, cx);
        cx.emit(InputEvent::Change);
    });
}

impl RenderOnce for SearchField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        if self.hotkey {
            super::page_search::claim(&self.state, cx);
        }
        let p = theme::palette();
        let focus = self.state.read(cx).focus_handle(cx);
        let focused = focus.contains_focused(window, cx);
        let value = self.state.read(cx).value();
        let active = !value.trim().is_empty();
        // `--surface-2` pour la pilule de recherche ; une autre habit si on en donne un.
        let look = self.look.unwrap_or(FieldLook {
            fill: p.surface_2,
            ..FieldLook::theme()
        });
        super::field::project_ink(&self.state, look.ink, cx);
        let mut shadows = vec![theme::ShadowLayer {
            x: 0.0,
            y: 0.0,
            blur: 0.0,
            spread: if focused { 1.5 } else { 1.0 },
            color: if focused { look.accent } else { look.edge },
            inset: true,
        }];
        if focused {
            shadows.push(theme::ShadowLayer {
                x: 0.0,
                y: 0.0,
                blur: 0.0,
                spread: 3.0,
                color: gpui::Rgba { a: 0.22, ..look.accent },
                inset: false,
            });
        }
        let glass = if active || focused {
            p.text_primary
        } else {
            p.text_tertiary
        };
        let status = active.then(|| {
            let status = div()
                .flex()
                .flex_none()
                .h(px(32.0))
                .items_center()
                .px(px(4.0))
                .text_size(px(12.0))
                .text_color(p.text_tertiary);
            if self.busy {
                status.child(icon(Icon::CircleNotch, px(16.0), p.text_secondary))
            } else if let Some(count) = self.result_count {
                status.child(i18n::tr_with(
                    "common:searchResultCount",
                    &[("count", count.to_string())],
                ))
            } else {
                status
            }
        });
        let clear_state = self.state.clone();
        let clear_button = (!value.is_empty()).then(|| {
            IconButton::new("search-field-clear", Icon::X)
                .size(ButtonSize::Small)
                .on_click(move |_, window, cx| clear(&clear_state, window, cx))
        });
        let escape_state = self.state.clone();
        div()
            .w_full()
            .h(px(if self.large { 56.0 } else { 40.0 }))
            .flex()
            .items_center()
            .gap(px(if self.large { 12.0 } else { 8.0 }))
            .pl(px(if self.large { 16.0 } else { 14.0 }))
            .pr(px(4.0))
            .rounded(theme::RADIUS_PILL)
            .bg(look.fill)
            .shadow(theme::box_shadow(&shadows))
            .text_size(px(if self.large { 16.0 } else { 14.0 }))
            .text_color(look.ink)
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                if event.keystroke.key != "escape" {
                    return;
                }
                cx.stop_propagation();
                if escape_state.read(cx).value().is_empty() {
                    window.blur(cx);
                } else {
                    clear(&escape_state, window, cx);
                }
            })
            .child(icon(Icon::MagnifyingGlass, px(if self.large { 20.0 } else { 16.0 }), glass).flex_none())
            .child(super::input_tip::input_slot(
                &self.state,
                px(if self.large { 16.0 } else { 14.0 }),
                window,
                cx,
            ))
            .children(status)
            .children(clear_button)
            // VIDE, un champ qui réclame ⌘K le dit (`<kbd>` de la recherche d'un hub : bordé, 11, quaternaire).
            .when(self.hotkey && value.is_empty(), |field| {
                field.child(
                    div()
                        .flex_none()
                        .mr(px(8.0))
                        .px(px(8.0))
                        .py(px(2.0))
                        .rounded(px(6.0))
                        .border_1()
                        .border_color(p.border_subtle)
                        .bg(p.fill_subtle)
                        .text_size(px(11.0))
                        .text_color(p.text_quaternary)
                        .child(crate::keys::search_shortcut()),
                )
            })
    }
}
