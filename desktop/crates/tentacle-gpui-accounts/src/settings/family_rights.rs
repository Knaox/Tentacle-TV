//! Le DROIT d'un profil, sous sa ligne (`RightToggle.tsx`) : « Peut créer des invités » pour un
//! membre, « Peut demander des films » pour un invité. Le propriétaire l'allume ou l'éteint (un
//! encart `--surface-2`, l'interrupteur à droite) ; les autres le LISENT (une coche et le libellé,
//! rien s'il n'est pas accordé). Le serveur reste seul juge : l'état montré est celui qu'il rend.
use std::collections::BTreeMap;

use gpui::{AnyElement, Context, IntoElement, ParentElement, Styled, div, px};
use serde_json::Value;
use tentacle_client::{FamilyIntent, FamilyServerIntent, ServerFamily};
use tentacle_gpui_kit::{Icon, engine, i18n, icon, theme};

use super::controls::toggle_switch;
use super::page::SettingsPage;

/// Le droit d'un profil : son nom côté serveur, et s'il est accordé.
fn right_of(profile: &Value) -> Option<(&'static str, bool)> {
    match profile["kind"].as_str()? {
        "member" if profile["parent"].as_bool() != Some(true) => Some((
            "createGuests",
            profile["rights"]["createGuests"].as_bool() == Some(true),
        )),
        // `guestRights` absent : un serveur d'avant, aucun droit à dire.
        "guest" if profile.get("guestRights").is_some() => Some((
            "requestTitles",
            profile["guestRights"]["requestTitles"].as_bool() == Some(true),
        )),
        _ => None,
    }
}

impl SettingsPage {
    /// L'encart (ou la coche) du droit de `profile` ; `None` : aucun droit à dire.
    pub(super) fn right_block(
        &self,
        found: &ServerFamily,
        profile: &Value,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let p = theme::palette();
        let (right, granted) = right_of(profile)?;
        let user_id = profile["userId"].as_str()?.to_owned();
        let editable = found
            .reading
            .profiles
            .iter()
            .find(|reading| reading.user_id.eq_ignore_ascii_case(&user_id))
            .is_some_and(|reading| reading.actions.right == Some(right));
        let label = i18n::tr(&format!("family:rights.{right}"));
        if !editable {
            return granted.then(|| {
                div()
                    .mt(px(4.0))
                    .flex()
                    .items_center()
                    .gap(px(4.0))
                    .text_size(px(12.0))
                    .text_color(p.text_tertiary)
                    .child(icon(Icon::CheckBold, px(12.0), p.accent))
                    .child(label)
                    .into_any_element()
            });
        }
        let flips = self.right_flips.get(&user_id).copied().unwrap_or(0);
        // Un identifiant PAR PROFIL (D-42) : partagé, l'état d'élément du kit l'était aussi.
        let id = if right == "createGuests" {
            format!("settings.family.right.member.{user_id}")
        } else {
            format!("settings.family.right.guest.{user_id}")
        };
        let toggle = toggle_switch(
            id,
            granted,
            flips,
            Box::new(cx.listener(move |page, _, _, cx| page.flip_right(user_id.clone(), right, !granted, cx))),
        );
        Some(
            div()
                .mt(px(8.0))
                .flex()
                .items_start()
                .justify_between()
                .gap(px(12.0))
                .rounded(theme::RADIUS_LG)
                .bg(p.surface_2)
                .px(px(12.0))
                .py(px(10.0))
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .child(
                            div()
                                .text_size(px(12.0))
                                .font_weight(theme::WEIGHT_SEMIBOLD)
                                .text_color(p.text_primary)
                                .child(label),
                        )
                        .child(
                            div()
                                .mt(px(2.0))
                                .text_size(px(12.0))
                                .line_height(px(19.5))
                                .text_color(p.text_tertiary)
                                .child(i18n::tr(&format!("family:rights.{right}Hint"))),
                        ),
                )
                .child(div().flex_none().child(toggle))
                .into_any_element(),
        )
    }

    /// La famille se relit (après un geste).
    pub(super) fn reload_family(&mut self, cx: &mut Context<Self>) {
        self.docs
            .family
            .reload(cx, |page| &mut page.docs.family, super::family_card::read_family);
    }

    /// Le geste part au serveur (`setMemberRights` / `setGuestRights`), puis la famille se relit.
    fn flip_right(&mut self, user_id: String, right: &'static str, next: bool, cx: &mut Context<Self>) {
        *self.right_flips.entry(user_id.clone()).or_default() += 1;
        let name = if right == "createGuests" {
            "setMemberRights"
        } else {
            "setGuestRights"
        };
        let client = engine::client(cx);
        cx.spawn(async move |page, cx| {
            let intent = FamilyServerIntent::ServerCall {
                name: name.to_owned(),
                params: BTreeMap::from([("userId".to_owned(), user_id)]),
                query: BTreeMap::new(),
                body: Some(Value::Object(serde_json::Map::from_iter([(
                    right.to_owned(),
                    Value::Bool(next),
                )]))),
            };
            let _ = client.ask(FamilyIntent::Server(Box::new(intent))).await;
            let fresh = super::family_card::read_family(client).await;
            let _ = page.update(cx, |page, cx| {
                if let Ok(fresh) = fresh {
                    page.docs.family.set(fresh);
                }
                cx.notify();
            });
        })
        .detach();
    }
}
