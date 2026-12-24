//! La CONFIRMATION d'un geste, déclarée par l'extension : un titre, une phrase, le mot du bouton —
//! et, avec des champs (« quelles saisons », « supprimer aussi les fichiers »), une feuille dont les
//! valeurs partent dans le corps du geste. Sur la modale du kit, à l'habit de son dialogue de
//! confirmation (`ConfirmDialog.tsx`) : « Annuler » à gauche de l'action, Échap et le voile annulent.
use std::collections::BTreeMap;

use gpui::{App, AppContext, Context, Entity, IntoElement, Render, WeakEntity, Window, div, prelude::*, px};
use tentacle_client::{ViewAction, ViewActionTone, ViewValue};
use tentacle_gpui_kit::components::{Button, ButtonVariant, dialog, modal};
use tentacle_gpui_kit::{bench, t};

use crate::fields::{FieldLayout, FieldSet};
use crate::pane::Pane;

/// Une fenêtre qui demande quelque chose ; une fenêtre qui confirme seulement.
const WIDE: f32 = 520.0;
const NARROW: f32 = 420.0;

struct ConfirmSheet {
    pane: WeakEntity<Pane>,
    action: ViewAction,
    scope: String,
    values: BTreeMap<String, ViewValue>,
    ids: Option<Vec<String>>,
    fields: Option<Entity<FieldSet>>,
}

/// Ouvre la confirmation du geste ; confirmé, il part avec les valeurs saisies.
pub fn open(
    pane: WeakEntity<Pane>,
    action: ViewAction,
    scope: String,
    values: BTreeMap<String, ViewValue>,
    ids: Option<Vec<String>>,
    cx: &mut App,
) {
    let has_fields = action
        .confirm
        .as_ref()
        .is_some_and(|confirm| !confirm.fields.is_empty());
    modal::open(cx, if has_fields { WIDE } else { NARROW }, move |_, cx| {
        cx.new(|cx| {
            let fields = action
                .confirm
                .as_ref()
                .filter(|confirm| !confirm.fields.is_empty())
                .map(|confirm| {
                    let declared = confirm.fields.clone();
                    cx.new(|_| FieldSet::new(format!("confirm:{scope}"), declared, FieldLayout::Stacked))
                });
            ConfirmSheet {
                pane,
                action,
                scope,
                values,
                ids,
                fields,
            }
        })
        .into()
    });
}

impl ConfirmSheet {
    fn confirm(&mut self, cx: &mut Context<Self>) {
        let mut values = self.values.clone();
        if let Some(fields) = &self.fields {
            if fields.read(cx).missing_required() {
                fields.update(cx, |fields, cx| {
                    fields.flagged = true;
                    cx.notify();
                });
                return;
            }
            values.extend(fields.read(cx).values());
        }
        // Le geste part SANS sa confirmation (elle vient d'être donnée).
        let mut action = self.action.clone();
        action.confirm = None;
        let (scope, ids) = (self.scope.clone(), self.ids.clone());
        modal::close(cx);
        let _ = self
            .pane
            .update(cx, |pane, cx| pane.run(&action, &scope, values, ids, cx));
    }
}

impl Render for ConfirmSheet {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(confirm) = self.action.confirm.clone() else {
            return div().into_any_element();
        };
        let variant = match self.action.tone {
            ViewActionTone::Danger => ButtonVariant::Danger,
            _ => ButtonVariant::Solid,
        };
        let count = self.ids.as_ref().map_or(0, Vec::len);
        let label = confirm.confirm.replace("{count}", &count.to_string());
        div()
            .w_full()
            .p(dialog::PAD)
            .flex()
            .flex_col()
            .gap(px(12.0))
            .children(bench::probe("ext.confirm"))
            .child(dialog::title(
                confirm.title.clone(),
                if self.fields.is_some() { WIDE } else { NARROW },
            ))
            .children(confirm.text.as_ref().map(|text| dialog::text(text.clone()).mt_0()))
            .children(self.fields.clone().map(|fields| div().mt(px(4.0)).child(fields)))
            .child(
                div()
                    .mt(px(12.0))
                    .flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(
                        Button::new("ext-confirm-cancel", t!("extensionViews:cancel"))
                            .variant(ButtonVariant::Soft)
                            .on_click(|_, _, cx| modal::close(cx)),
                    )
                    .child(
                        Button::new("ext-confirm-ok", label)
                            .variant(variant)
                            .on_click(cx.listener(|sheet, _, _, cx| sheet.confirm(cx))),
                    ),
            )
            .into_any_element()
    }
}
