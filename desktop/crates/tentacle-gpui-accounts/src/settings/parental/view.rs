//! La mise en page du dialogue : l'en-tête (plaque au bouclier, titre, phrase), le corps qui défile
//! (le plafond, les quatre champs), le pied (ce qui sera en vigueur, « Retirer le contrôle » d'un
//! membre, « Annuler », « Enregistrer »).
use gpui::{Context, IntoElement, ParentElement, Render, Styled, Window, div, prelude::*, px};
use tentacle_client::parental_model;
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, modal};
use tentacle_gpui_kit::{Icon, i18n, icon, t, theme};

use super::ParentalDialog;

impl ParentalDialog {
    /// La note du plafond, nommée (deux noms au plus), sinon son score.
    fn ceiling_rating(&self) -> Option<String> {
        let ceiling = self.ceiling.as_ref()?;
        let score = ceiling.max_parental_rating?;
        let choices = parental_model::rating_choices(self.ratings());
        let choice = parental_model::current_rating(&choices, Some(score), ceiling.max_parental_sub_rating)?;
        Some(if choice.names.is_empty() {
            score.to_string()
        } else {
            parental_model::rating_label(&choice, Some(2))
        })
    }

    fn ceiling_text(&self) -> String {
        let name = self.name.clone();
        let mut parts = Vec::new();
        if self.member {
            parts.push(t!("familyWeb:parental.memberCeiling", name = name));
            if let Some(rating) = self.ceiling_rating() {
                parts.push(t!("familyWeb:parental.memberCeilingRating", rating = rating));
            }
        } else {
            parts.push(t!(
                "familyWeb:parental.ceiling",
                name = name,
                creator = self.creator.clone()
            ));
            if let Some(rating) = self.ceiling_rating() {
                parts.push(t!(
                    "familyWeb:parental.ceilingRating",
                    creator = self.creator.clone(),
                    rating = rating
                ));
            }
        }
        parts.join(" ")
    }

    fn effective(&self) -> Option<String> {
        let ceiling = self.ceiling.as_ref()?;
        let choices = parental_model::rating_choices(self.ratings());
        let parts = parental_model::effective_parental_summary(ceiling, &self.draft, &choices);
        Some(
            parts
                .into_iter()
                .map(|part| {
                    let values: Vec<(&str, String)> = part.values;
                    i18n::tr_with(&format!("userRights:{}", part.key), &values)
                })
                .collect::<Vec<_>>()
                .join(" · "),
        )
    }
}

impl Render for ParentalDialog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let name = self.name.clone();
        let header = div()
            .flex()
            .items_start()
            .gap(px(12.0))
            .p(px(24.0))
            .pb(px(16.0))
            .border_b_1()
            .border_color(p.border_subtle)
            .child(
                div()
                    .size(px(40.0))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(theme::RADIUS_XL)
                    .bg(p.accent_soft)
                    .child(icon(Icon::ShieldCheck, px(20.0), p.accent)),
            )
            .child(
                div()
                    .min_w_0()
                    .child(
                        div()
                            .text_size(px(18.0))
                            .font_weight(theme::WEIGHT_BOLD)
                            .text_color(p.text_primary)
                            .child(t!("familyWeb:parental.title", name = name.clone())),
                    )
                    .child(
                        div()
                            .mt(px(4.0))
                            .text_size(px(14.0))
                            .line_height(px(22.75))
                            .text_color(p.text_tertiary)
                            .child(t!("familyWeb:parental.intro", name = name.clone())),
                    ),
            );
        let failed = matches!(self.options, Some(None));
        let body = div()
            .id("parental-body")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .p(px(24.0))
            .flex()
            .flex_col()
            .gap(px(24.0))
            .child(
                div()
                    .rounded(theme::RADIUS_MD)
                    .bg(p.surface_2)
                    .px(px(12.0))
                    .py(px(10.0))
                    .text_size(px(12.0))
                    .line_height(px(19.5))
                    .text_color(p.text_secondary)
                    .child(self.ceiling_text()),
            )
            .children(failed.then(|| {
                div()
                    .text_size(px(14.0))
                    .text_color(p.status_error_fg)
                    .child(t!("familyWeb:parental.optionsError"))
            }))
            .child(self.rating_field(cx))
            .child(self.unrated_field(cx))
            .child(self.tags_field(cx))
            .child(self.schedules_field(cx));
        let removable = self.member && parental_model::has_guest_parental(&self.initial);
        let unchanged = self.draft == self.initial;
        let footer = div()
            .p(px(16.0))
            .border_t_1()
            .border_color(p.border_subtle)
            .flex()
            .flex_col()
            .gap(px(12.0))
            .children(self.effective().map(|effective| {
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(4.0))
                    .text_size(px(12.0))
                    .line_height(px(19.5))
                    .child(
                        div()
                            .font_weight(theme::WEIGHT_SEMIBOLD)
                            .text_color(p.text_primary)
                            .child(t!("familyWeb:parental.effective", name = name.clone())),
                    )
                    .child(div().text_color(p.text_secondary).child(effective))
            }))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .children(removable.then(|| {
                        Button::new("parental-remove", t!("familyWeb:parental.remove"))
                            .variant(ButtonVariant::Danger)
                            .size(ButtonSize::Small)
                            .disabled(self.pending)
                            .on_click(cx.listener(|dialog, _, _, cx| dialog.remove(cx)))
                    }))
                    .child(div().flex_1())
                    .child(
                        Button::new("parental-cancel", t!("familyWeb:parental.cancel"))
                            .variant(ButtonVariant::Soft)
                            .disabled(self.pending)
                            .on_click(|_, _, cx| modal::close(cx)),
                    )
                    .child(
                        Button::new("parental-save", t!("familyWeb:parental.save"))
                            .variant(ButtonVariant::Solid)
                            .disabled(self.pending || unchanged)
                            .on_click(cx.listener(|dialog, _, _, cx| dialog.save(cx))),
                    ),
            );
        div()
            .flex()
            .flex_col()
            .max_h(px(720.0))
            .child(header)
            .child(body)
            .child(footer)
    }
}
