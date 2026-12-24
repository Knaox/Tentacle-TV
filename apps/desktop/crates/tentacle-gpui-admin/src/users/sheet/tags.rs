//! Les étiquettes autorisées et bloquées (`TagListField.tsx`) : les puces posées (une croix
//! chacune), sinon « Aucune étiquette » ; le champ et « Ajouter » (Entrée aussi). Les étiquettes
//! connues de la bibliothèque se proposent sous le champ, filtrées par la saisie (la `datalist` du
//! web : ici des puces à cliquer). Chaque geste écrit la liste entière du champ.
use gpui::{Context, Div, ParentElement, SharedString, Styled, Window, div, prelude::FluentBuilder, px};
use serde_json::{Value, json};
use tentacle_client::{AdminUserSheet, parental_model};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, Chip, Field};
use tentacle_gpui_kit::{Icon, t, theme};

use super::UserSheet;
use super::bodies::strings;
use super::rows::{labelled, right_error};

/// Six suggestions au plus sous le champ (le web en offre trente dans une liste native).
const SUGGESTIONS: usize = 6;

/// Une étiquette, sa croix (ou son « + » quand elle se propose).
fn chip(id: String, text: String, trailing: Icon, enabled: bool) -> Chip {
    Chip::new(SharedString::from(id), text)
        .trailing(trailing)
        .disabled(!enabled)
}

impl UserSheet {
    fn tag_input_of(&self, field: &str) -> &gpui::Entity<tentacle_gpui_kit::components::InputState> {
        &self.tag_inputs[usize::from(field == "blockedTags")]
    }

    fn current_tags(&self, field: &str) -> Option<Vec<String>> {
        let rights = self.sheet.get()?.rights.as_ref()?;
        Some(strings(rights, field))
    }

    /// Entrée ou « Ajouter » : l'étiquette tapée rejoint la liste (sans doublon), le champ se vide.
    pub(super) fn add_typed_tag(&mut self, field: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(tags) = self.current_tags(field) else { return };
        if self.is_pending(field) {
            return;
        }
        let input = self.tag_input_of(field).clone();
        let typed = input.read(cx).value().to_string();
        let next = parental_model::add_tag(&tags, &typed);
        if next.len() > tags.len() {
            input.update(cx, |state, cx| state.set_value("", window, cx));
            self.write_field(field, json!(next), cx);
        }
    }

    pub(super) fn tags_field(
        &self,
        field: &'static str,
        rights: &Value,
        view: &AdminUserSheet,
        cx: &mut Context<Self>,
    ) -> Div {
        let p = theme::palette();
        let tags = strings(rights, field);
        let pending = self.is_pending(field);
        let posted = if tags.is_empty() {
            div()
                .mt(px(8.0))
                .text_size(px(12.0))
                .text_color(p.text_tertiary)
                .child(t!("userRights:parental.tagEmpty"))
        } else {
            let chips: Vec<_> = tags
                .iter()
                .map(|tag| {
                    let removed = tag.clone();
                    let current = tags.clone();
                    chip(format!("right-{field}-{tag}"), tag.clone(), Icon::XBold, !pending).on_click(cx.listener(
                        move |sheet, _, _, cx| {
                            let next = parental_model::remove_tag(&current, &removed);
                            sheet.write_field(field, json!(next), cx);
                        },
                    ))
                })
                .collect();
            div().mt(px(8.0)).flex().flex_wrap().gap(px(6.0)).children(chips)
        };
        let input = self.tag_input_of(field);
        let typed = input.read(cx).value().to_string();
        let can_add = !parental_model::normalize_tag(&typed).is_empty()
            && parental_model::add_tag(&tags, &typed).len() > tags.len();
        // Comme la liste native du web : rien tant qu'on n'a rien tapé.
        let offered = if typed.trim().is_empty() {
            Vec::new()
        } else {
            parental_model::tag_suggestions(&view.known_tags, &tags, &typed, SUGGESTIONS)
        };
        let suggestions: Vec<_> = offered
            .into_iter()
            .map(|tag| {
                let picked = tag.clone();
                let current = tags.clone();
                chip(format!("right-{field}-suggest-{tag}"), tag, Icon::PlusBold, !pending).on_click(cx.listener(
                    move |sheet, _, _, cx| {
                        let next = parental_model::add_tag(&current, &picked);
                        sheet.write_field(field, json!(next), cx);
                    },
                ))
            })
            .collect();
        let add = Button::new(
            SharedString::from(format!("right-{field}-add")),
            t!("userRights:parental.tagAdd"),
        )
        .variant(ButtonVariant::Soft)
        .size(ButtonSize::Small)
        .icon(Icon::PlusBold)
        .disabled(pending || !can_add)
        .on_click(cx.listener(move |sheet, _, window, cx| sheet.add_typed_tag(field, window, cx)));
        labelled(
            t!(&format!("userRights:fields.{field}.label")),
            t!(&format!("userRights:fields.{field}.hint")),
        )
        .child(posted)
        .child(
            div()
                .mt(px(8.0))
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(div().flex_1().min_w_0().child(Field::new(input)))
                .child(add),
        )
        .when(!suggestions.is_empty(), |field| {
            field.child(div().mt(px(6.0)).flex().flex_wrap().gap(px(6.0)).children(suggestions))
        })
        .children(right_error(self.error_for(field)))
    }
}
