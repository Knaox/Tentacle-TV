//! Le FORMULAIRE : ses champs (un jeu, gardé d'une relecture à l'autre), puis son bouton d'envoi
//! et ses gestes secondaires (« Tester » : un `call` qui reçoit les mêmes valeurs et ne relit rien).
//! Entrée dans un champ envoie. Un champ obligatoire resté vide se signale ; rien ne part.
use gpui::{AnyElement, Context, Div, IntoElement, div, prelude::*, px};
use tentacle_client::{ViewAction, ViewField};
use tentacle_gpui_kit::bench;
use tentacle_gpui_kit::components::{Button, ButtonSize};

use super::buttons::{busy_pill, label_of};
use crate::act::run_key;
use crate::fields::FieldLayout;
use crate::look;
use crate::pane::Pane;
use crate::pane::forms::FieldSink;

impl Pane {
    /// Un bouton du formulaire : il envoie les VALEURS des champs avec son geste.
    fn form_button(&mut self, scope: &str, action: &ViewAction, cx: &mut Context<Self>) -> AnyElement {
        if self.running.contains(&run_key(scope, &action.id)) {
            return busy_pill(label_of(action, None), ButtonSize::Medium).into_any_element();
        }
        let mut button = Button::new(look::id(scope, &format!("act-{}", action.id)), label_of(action, None))
            .variant(look::button_variant(action.tone))
            .disabled(action.disabled);
        if let Some(glyph) = look::action_glyph(action) {
            button = button.icon(glyph);
        }
        let (action_owned, scope_owned) = (action.clone(), scope.to_owned());
        div()
            .relative()
            .flex_none()
            .child(button.on_click(cx.listener(move |pane, _, _, cx| {
                cx.stop_propagation();
                pane.submit_form(&scope_owned, &action_owned, cx);
            })))
            .children(bench::probe(format!("ext.action.{}", action.id)))
            .into_any_element()
    }

    pub(super) fn form_node(
        &mut self,
        id: &str,
        fields: &[ViewField],
        submit: &ViewAction,
        secondary: &[ViewAction],
        cx: &mut Context<Self>,
    ) -> Div {
        let scope = format!("form:{id}");
        let sink = FieldSink::Form { submit: submit.clone() };
        let set = self.field_set(&scope, fields, FieldLayout::Stacked, sink, cx);
        let mut buttons = div().flex().flex_wrap().items_center().gap(px(8.0));
        buttons = buttons.child(self.form_button(&scope, submit, cx));
        for action in secondary {
            buttons = buttons.child(self.form_button(&scope, action, cx));
        }
        div()
            .w_full()
            .max_w(px(640.0))
            .flex()
            .flex_col()
            .gap(px(18.0))
            .child(set)
            .child(buttons)
    }
}
