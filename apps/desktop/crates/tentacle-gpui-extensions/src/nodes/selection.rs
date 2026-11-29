//! Le mode SÉLECTION d'une collection (`select`) : « Sélectionner » l'ouvre, chaque élément se
//! coche, et la barre des gestes groupés paraît — chacun reçoit `ids` (les éléments choisis) dans
//! son corps, `{count}` de son libellé vaut leur nombre. Un geste abouti, « Terminé » ou un
//! changement d'état de la vue en sortent.
use gpui::{Context, Div, div, prelude::*, px};
use tentacle_client::{ViewAction, ViewSelect};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant};
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{bench, t};

use super::buttons::label_of;
use crate::act::run_key;
use crate::look;
use crate::pane::Pane;

impl Pane {
    pub(super) fn is_selecting(&self, key: &str) -> bool {
        self.ui.selecting.as_deref() == Some(key)
    }

    /// La tête d'une collection : l'entrée du mode sélection, à droite. Le TOTAL ne s'y écrit pas
    /// (la vue dit ses comptes elle-même, dans un titre ou une phrase : « Plus de 20 000 titres »).
    pub(super) fn collection_head(
        &mut self,
        key: &str,
        select: Option<&ViewSelect>,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let selectable = select.is_some_and(|select| !select.actions.is_empty());
        if !selectable {
            return None;
        }
        // Monté au bout de la rangée d'outils qui précède (« Mes demandes » de la référence) : rien ici.
        if self.ui.lifted_select.as_deref() == Some(key) {
            return None;
        }
        let head = div()
            .w_full()
            .min_h(px(32.0))
            .flex()
            .items_center()
            .justify_end()
            .gap(px(12.0))
            .child(self.select_toggle(key, false, cx));
        Some(head)
    }

    /// L'entrée du mode sélection : un bouton discret au-dessus de la collection, ou (`pill`) la
    /// pastille de la rangée d'outils (`pill(false)` de la référence : 36, cerclée, 13 demi-gras).
    pub(super) fn select_toggle(&mut self, key: &str, pill: bool, cx: &mut Context<Self>) -> gpui::AnyElement {
        let selecting = self.is_selecting(key);
        let label = if selecting {
            t!("extensionViews:done")
        } else {
            t!("extensionViews:select")
        };
        let owner = key.to_owned();
        let toggle = move |pane: &mut Pane, cx: &mut Context<Pane>| {
            if pane.is_selecting(&owner) {
                pane.ui.leave_selection();
            } else {
                pane.ui.selected.clear();
                pane.ui.selecting = Some(owner.clone());
            }
            cx.notify();
        };
        if !pill {
            return Button::new(look::id(key, "select"), label)
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Small)
                .on_click(cx.listener(move |pane, _, _, cx| toggle(pane, cx)))
                .into_any_element();
        }
        let p = theme::palette();
        div()
            .id(look::id(key, "select"))
            .flex_none()
            .h(px(36.0))
            .px(px(14.0))
            .flex()
            .items_center()
            .rounded(theme::RADIUS_PILL)
            .border_1()
            .border_color(p.border_subtle)
            .bg(p.fill_subtle)
            .text_size(px(13.0))
            .font_weight(theme::WEIGHT_SEMIBOLD)
            .text_color(p.text_secondary)
            .cursor_pointer()
            .hover(move |style| style.bg(p.fill_soft).text_color(p.text_primary))
            .child(label)
            .on_click(cx.listener(move |pane, _, _, cx| toggle(pane, cx)))
            .into_any_element()
    }

    /// La barre des gestes groupés (seulement en mode sélection).
    pub(super) fn selection_bar(
        &mut self,
        key: &str,
        select: Option<&ViewSelect>,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let select = select.filter(|_| self.is_selecting(key))?;
        let p = theme::palette();
        let count = self.ui.selected.len();
        let mut bar = div()
            .w_full()
            .px(px(14.0))
            .py(px(10.0))
            .flex()
            .items_center()
            .gap(px(10.0))
            .rounded(theme::RADIUS_LG)
            .bg(p.surface_2)
            .children(bench::probe("ext.selection"))
            .child(
                div()
                    .flex_1()
                    .text_size(px(14.0))
                    .font_weight(WEIGHT_SEMIBOLD)
                    .text_color(p.text_primary)
                    .child(t!("extensionViews:selected", count = count)),
            );
        for action in &select.actions {
            bar = bar.child(self.bulk_button(key, action, count, cx));
        }
        Some(bar)
    }

    fn bulk_button(&mut self, key: &str, action: &ViewAction, count: usize, cx: &mut Context<Self>) -> Button {
        let scope = format!("{key}/bulk");
        let busy = self.running.contains(&run_key(&scope, &action.id));
        let mut button = Button::new(
            look::id(key, &format!("bulk-{}", action.id)),
            label_of(action, Some(count)),
        )
        .variant(look::button_variant(action.tone))
        .size(ButtonSize::Small)
        .disabled(action.disabled || count == 0 || busy);
        if let Some(glyph) = look::action_glyph(action) {
            button = button.icon(glyph);
        }
        let action = action.clone();
        button.on_click(cx.listener(move |pane, _, _, cx| {
            cx.stop_propagation();
            let ids: Vec<String> = pane.ui.selected.iter().cloned().collect();
            pane.act(&action, &scope, Default::default(), Some(ids), cx);
        }))
    }
}
