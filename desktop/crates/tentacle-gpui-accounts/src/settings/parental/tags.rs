//! Les étiquettes bloquées (`TagListField.tsx`) : les puces posées (une croix chacune), sinon « Aucune
//! étiquette » ; le champ et « Ajouter » (Entrée aussi). Les étiquettes connues de la bibliothèque se
//! proposent sous le champ, filtrées par la saisie (la `datalist` du web : ici des puces à cliquer).
use gpui::{Context, Div, ParentElement, SharedString, Styled, div, prelude::*, px};
use tentacle_client::parental_model;
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, Field};
use tentacle_gpui_kit::{Icon, icon, t, theme};

use super::ParentalDialog;
use super::fields::labelled;

/// Six suggestions au plus sous le champ (le web en offre trente dans une liste native).
const SUGGESTIONS: usize = 6;

fn chip(id: String, text: String, trailing: Icon) -> gpui::Stateful<Div> {
    let p = theme::palette();
    div()
        .id(SharedString::from(id))
        .flex()
        .items_center()
        .gap(px(4.0))
        .max_w(px(220.0))
        .pl(px(10.0))
        .pr(px(6.0))
        .py(px(3.0))
        .rounded(theme::RADIUS_PILL)
        .bg(p.fill_subtle)
        .border_1()
        .border_color(p.border_subtle)
        .text_size(px(13.0))
        .text_color(p.text_primary)
        .cursor_pointer()
        .hover(move |s| s.bg(p.fill_soft))
        .child(div().min_w_0().truncate().child(text))
        .child(icon(trailing, px(14.0), p.text_tertiary))
}

impl ParentalDialog {
    pub(super) fn tags_field(&self, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let tags = self.draft.blocked_tags.clone();
        let posted = if tags.is_empty() {
            div()
                .mt(px(8.0))
                .text_size(px(12.0))
                .text_color(p.text_tertiary)
                .child(t!("userRights:parental.tagEmpty"))
        } else {
            div()
                .mt(px(8.0))
                .flex()
                .flex_wrap()
                .gap(px(6.0))
                .children(tags.iter().map(|tag| {
                    let removed = tag.clone();
                    chip(format!("parental-tag-{tag}"), tag.clone(), Icon::XBold).on_click(cx.listener(
                        move |dialog, _, _, cx| {
                            if !dialog.pending {
                                dialog.draft.blocked_tags =
                                    parental_model::remove_tag(&dialog.draft.blocked_tags, &removed);
                                cx.notify();
                            }
                        },
                    ))
                }))
        };
        let typed = self.tag_input.read(cx).value().to_string();
        let can_add = !parental_model::normalize_tag(&typed).is_empty()
            && parental_model::add_tag(&tags, &typed).len() > tags.len();
        let known = self
            .options
            .as_ref()
            .and_then(Option::as_ref)
            .map(|options| options.known_tags.clone())
            .unwrap_or_default();
        let suggestions = parental_model::tag_suggestions(&known, &tags, &typed, SUGGESTIONS);
        let add = Button::new("parental-tag-add", t!("userRights:parental.tagAdd"))
            .variant(ButtonVariant::Soft)
            .size(ButtonSize::Small)
            .disabled(self.pending || !can_add)
            .on_click(cx.listener(|dialog, _, window, cx| dialog.add_typed_tag(window, cx)));
        labelled(
            t!("userRights:fields.blockedTags.label"),
            t!("userRights:fields.blockedTags.hint"),
        )
        .child(posted)
        .child(
            div()
                .mt(px(8.0))
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(div().flex_1().min_w_0().child(Field::new(&self.tag_input)))
                .child(add),
        )
        .children((!suggestions.is_empty()).then(|| {
            div()
                .mt(px(6.0))
                .flex()
                .flex_wrap()
                .gap(px(6.0))
                .children(suggestions.into_iter().map(|tag| {
                    let picked = tag.clone();
                    chip(format!("parental-suggest-{tag}"), tag, Icon::PlusBold).on_click(cx.listener(
                        move |dialog, _, _, cx| {
                            if !dialog.pending {
                                dialog.draft.blocked_tags =
                                    parental_model::add_tag(&dialog.draft.blocked_tags, &picked);
                                cx.notify();
                            }
                        },
                    ))
                }))
        }))
    }
}
