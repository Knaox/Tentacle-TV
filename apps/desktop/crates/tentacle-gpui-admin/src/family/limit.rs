//! « Profils par famille » (D-37, serveur `family.profilesLimit`, 1.51.0) : la limite de profils
//! d'une famille, propriétaire et invités compris, de 2 au plafond du contrat. Le même choix en
//! pastilles que les positions des autres rangées ; la valeur rendue est celle que le serveur
//! RÉPOND, jamais celle qu'on a cliquée. Fonction nouvelle : la référence CEF n'a pas d'écran.
use gpui::{
    Context, Div, FontWeight, InteractiveElement, ParentElement, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder, px,
};
use tentacle_client::{AdminFamilyProfilesLimit, AdminIntent};
use tentacle_gpui_kit::{t, theme};

use super::FamilyPage;

impl FamilyPage {
    fn set_max_profiles(&mut self, value: i64, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.send(
            AdminIntent::FamilyMaxProfilesSet { value },
            "familyWeb:admin.saveError",
            cx,
        );
        cx.notify();
    }

    pub(super) fn limit_row(&self, limit: AdminFamilyProfilesLimit, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let mut segments = div()
            .flex()
            .p(px(2.0))
            .gap(px(2.0))
            .rounded(theme::RADIUS_PILL)
            .bg(p.fill_subtle);
        for value in limit.min..=limit.max {
            let on = value == limit.value;
            segments = segments.child(
                div()
                    .id(("family-max-profiles", value as usize))
                    .h(px(32.0))
                    .min_w(px(40.0))
                    .px(px(12.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(theme::RADIUS_PILL)
                    .text_size(px(13.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .cursor_pointer()
                    .when(on, |segment| {
                        segment
                            .bg(p.surface_3)
                            .text_color(p.text_primary)
                            .shadow(theme::elev_1())
                    })
                    .when(!on, |segment| {
                        segment
                            .text_color(p.text_secondary)
                            .hover(|style| style.text_color(theme::palette().text_primary))
                    })
                    .child(value.to_string())
                    .on_click(cx.listener(move |page, _, _, cx| {
                        if !on {
                            page.set_max_profiles(value, cx);
                        }
                    })),
            );
        }
        let note = |text: String, color| {
            div()
                .text_size(px(12.0))
                .line_height(px(19.5))
                .text_color(color)
                .child(text)
        };
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(
                div()
                    .text_size(px(14.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text_primary)
                    .child(t!("familyWeb:admin.maxProfiles")),
            )
            .child(note(t!("familyWeb:admin.maxProfilesHint"), p.text_tertiary))
            .child(div().flex().child(segments))
            .child(note(
                t!("familyWeb:admin.maxProfilesDetail", max = limit.value),
                p.text_secondary,
            ))
    }
}
