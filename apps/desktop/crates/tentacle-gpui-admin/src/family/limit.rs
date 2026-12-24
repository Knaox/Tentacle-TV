//! « Profils par famille » (D-37, serveur `family.profilesLimit`, 1.50.0) : la limite de profils
//! d'une famille, propriétaire et invités compris, de 2 au plafond du contrat. Un choix
//! segmenté, comme les autres lignes ; la valeur rendue est celle que le serveur
//! RÉPOND, jamais celle qu'on a cliquée. Fonction nouvelle : la référence CEF n'a pas d'écran.
use gpui::{Context, Div, IntoElement, ParentElement, Styled, div, px};
use tentacle_client::{AdminFamilyProfilesLimit, AdminIntent};
use tentacle_gpui_kit::components::Segmented;
use tentacle_gpui_kit::{t, theme};

use super::FamilyPage;
use crate::pan;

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
        let page = cx.entity().downgrade();
        let mut segments = Segmented::new("family-max-profiles")
            .selected(limit.value.to_string())
            .on_select(move |key, _, cx| {
                let Ok(value) = key.parse() else { return };
                if value == limit.value {
                    return;
                }
                let _ = page.update(cx, |page, cx| page.set_max_profiles(value, cx));
            });
        for value in limit.min..=limit.max {
            segments = segments.option(value.to_string(), value.to_string());
        }
        let body = div()
            .max_w(px(620.0))
            .child(pan::name(t!("familyWeb:admin.maxProfiles")))
            .child(pan::hint(t!("familyWeb:admin.maxProfilesHint")))
            .child(
                pan::hint(t!("familyWeb:admin.maxProfilesDetail", max = limit.value))
                    .text_color(theme::palette().text_secondary),
            );
        pan::line_with(None, body, Some(segments.into_any_element()))
    }
}
