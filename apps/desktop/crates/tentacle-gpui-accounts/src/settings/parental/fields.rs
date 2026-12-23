//! La note maximale (`RatingSelect`) et les types bloqués sans note (`UnratedTypesField`) — le
//! libellé et l'aide de chaque champ (`fieldStyles.ts`), comme l'onglet de Jellyfin 10.11.
use gpui::{Context, Div, ParentElement, SharedString, Styled, div, prelude::*, px};
use tentacle_client::parental_model;
use tentacle_gpui_kit::components::Select;
use tentacle_gpui_kit::{t, theme};

use super::ParentalDialog;

const NONE: &str = "none";

/// `FIELD_LABEL` puis `FIELD_HINT`.
pub(super) fn labelled(label: String, hint: String) -> Div {
    let p = theme::palette();
    div()
        .child(
            div()
                .text_size(px(15.0))
                .line_height(px(22.0))
                .font_weight(theme::WEIGHT_SEMIBOLD)
                .text_color(p.text_primary)
                .child(label),
        )
        .child(
            div()
                .mt(px(2.0))
                .text_size(px(14.0))
                .line_height(px(20.0))
                .text_color(p.text_tertiary)
                .child(hint),
        )
}

impl ParentalDialog {
    pub(super) fn rating_field(&self, cx: &mut Context<Self>) -> Div {
        let choices = parental_model::rating_choices(self.ratings());
        let current = parental_model::current_rating(
            &choices,
            self.draft.max_parental_rating,
            self.draft.max_parental_sub_rating,
        );
        let unknown = current
            .as_ref()
            .filter(|current| !choices.iter().any(|choice| choice.key == current.key))
            .cloned();
        let mut select = Select::new(
            "parental-rating",
            current.as_ref().map_or(NONE.to_owned(), |c| c.key.clone()),
        )
        .disabled(self.pending)
        .option(NONE, t!("userRights:values.noLimit"));
        if let Some(unknown) = &unknown {
            select = select.option(
                unknown.key.clone(),
                t!("userRights:parental.unknownRating", score = unknown.score),
            );
        }
        for choice in &choices {
            select = select.option(choice.key.clone(), parental_model::rating_label(choice, None));
        }
        let dialog = cx.entity().downgrade();
        let select = select.on_select(move |key, _, cx| {
            let picked = choices.iter().find(|choice| choice.key == key).cloned();
            dialog
                .update(cx, |dialog, cx| {
                    dialog.draft.max_parental_rating = picked.as_ref().map(|choice| choice.score);
                    dialog.draft.max_parental_sub_rating = picked.and_then(|choice| choice.sub_score);
                    cx.notify();
                })
                .ok();
        });
        labelled(
            t!("userRights:fields.maxParentalRating.label"),
            t!("userRights:fields.maxParentalRating.hint"),
        )
        .child(div().mt(px(8.0)).child(select))
    }

    pub(super) fn unrated_field(&self, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let offered = self
            .options
            .as_ref()
            .and_then(Option::as_ref)
            .map(|options| options.unrated.clone())
            .unwrap_or_default();
        let shown = parental_model::unrated_types_shown(&offered, &self.draft.block_unrated_items);
        let pending = self.pending;
        let cells = shown.into_iter().map(|kind| {
            let on = self.draft.block_unrated_items.contains(&kind);
            let label = t!(&format!("userRights:parental.unrated.{kind}"));
            let key = kind.clone();
            div()
                .id(SharedString::from(format!("parental-unrated-{kind}")))
                .w_1_2()
                .min_h(px(36.0))
                .flex()
                .items_center()
                .gap(px(10.0))
                .px(px(4.0))
                .rounded(theme::RADIUS_MD)
                .text_size(px(14.0))
                .text_color(p.text_secondary)
                .when(!pending, |cell| {
                    cell.cursor_pointer().hover(|s| s.text_color(p.text_primary))
                })
                .child(super::super::check_box::check(on, true))
                .child(label)
                .on_click(cx.listener(move |dialog, _, _, cx| {
                    if dialog.pending {
                        return;
                    }
                    dialog.draft.block_unrated_items =
                        parental_model::toggle_in_list(&dialog.draft.block_unrated_items, &key, !on);
                    cx.notify();
                }))
        });
        labelled(
            t!("userRights:fields.blockUnratedItems.label"),
            t!("userRights:fields.blockUnratedItems.hint"),
        )
        .child(div().mt(px(8.0)).flex().flex_wrap().children(cells))
    }
}
