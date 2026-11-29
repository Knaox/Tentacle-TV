//! Le rôle « Parent » d'un membre et l'entrée du contrôle parental (`ProfileRow.tsx`, serveur
//! 1.30.0) : « Parent » se coche sous la ligne d'un membre (le propriétaire, `manageRoles`), grisé
//! tant qu'il a un contrôle parental ; « Contrôle parental » ouvre le dialogue d'un invité (mêmes
//! droits que son code) ou d'un membre mineur (`manageMinors`). Les gestes permis viennent du moteur
//! (`ProfileReading.role_actions`, `actions.pin`) ; la session doit gérer (`sessionManages`).
//!
//! ⚠️ NON ÉPROUVÉ — à éprouver par Damien : aucune écriture n'est permise ici sur sa vraie famille.
use std::collections::BTreeMap;

use gpui::{AnyElement, Context, IntoElement, ParentElement, SharedString, Styled, div, px};
use serde_json::{Value, json};
use tentacle_client::{FamilyIntent, FamilyServerIntent, ServerFamily, ServerProfileReading};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, toast};
use tentacle_gpui_kit::{Icon, engine, icon, t, theme};

use super::controls::toggle_switch;
use super::page::SettingsPage;

fn reading<'a>(found: &'a ServerFamily, profile: &Value) -> Option<&'a ServerProfileReading> {
    let user_id = profile["userId"].as_str()?;
    found
        .reading
        .profiles
        .iter()
        .find(|reading| reading.user_id.eq_ignore_ascii_case(user_id))
}

/// `sessionManages` : session personnelle, ou gestion ouverte par un code.
fn manages(found: &ServerFamily) -> bool {
    let account = &found.overview["account"];
    account["personalSession"].as_bool() == Some(true) || account["managing"].as_bool() == Some(true)
}

impl SettingsPage {
    /// « Contrôle parental » sous la ligne d'un invité ou d'un membre mineur.
    pub(super) fn parental_button(
        &self,
        found: &ServerFamily,
        profile: &Value,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let reading = reading(found, profile)?;
        let guest = profile["kind"].as_str() == Some("guest");
        // Le serveur qui sait le régler joint `parental` à chaque profil (1.30.0).
        let known = profile.get("parental").is_some();
        let member = !guest && reading.role_actions.member_parental;
        if !manages(found) || !(member || (guest && reading.actions.pin && known)) {
            return None;
        }
        let user_id = reading.user_id.clone();
        let creator = profile["createdByName"].as_str().unwrap_or_default().to_owned();
        let page = cx.entity().downgrade();
        let profile = profile.clone();
        Some(
            Button::new(
                SharedString::from(format!("family-parental-{user_id}")),
                t!("familyWeb:parental.open"),
            )
            .variant(ButtonVariant::Soft)
            .size(ButtonSize::Small)
            .on_click(move |_, _, cx| {
                super::parental::ParentalDialog::open(page.clone(), &profile, creator.clone(), member, cx)
            })
            .into_any_element(),
        )
    }

    /// « Parent » sous la ligne d'un membre : la coche (le propriétaire), sinon rien.
    pub(super) fn role_block(
        &self,
        found: &ServerFamily,
        profile: &Value,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let p = theme::palette();
        let reading = reading(found, profile)?;
        if !manages(found) || !reading.role_actions.role {
            return None;
        }
        let parent = reading.parent;
        let blocked = reading.role_actions.role_blocked_by_parental;
        let user_id = reading.user_id.clone();
        let flips = self.right_flips.get(&user_id).copied().unwrap_or(0);
        let toggle = toggle_switch(
            format!("settings.family.role.parent.{user_id}"),
            parent,
            flips,
            Box::new(cx.listener(move |page, _, _, cx| {
                if !blocked {
                    page.set_role(user_id.clone(), !parent, cx);
                }
            })),
        );
        let hint = if blocked {
            t!("familyWeb:roles.parentBlocked")
        } else {
            t!("familyWeb:roles.parentHint")
        };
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
                                .flex()
                                .items_center()
                                .gap(px(6.0))
                                .text_size(px(12.0))
                                .font_weight(theme::WEIGHT_SEMIBOLD)
                                .text_color(p.text_primary)
                                .child(icon(Icon::ShieldCheck, px(13.0), p.accent))
                                .child(t!("familyWeb:roles.parent")),
                        )
                        .child(
                            div()
                                .mt(px(2.0))
                                .text_size(px(12.0))
                                .line_height(px(19.5))
                                .text_color(p.text_tertiary)
                                .child(hint),
                        ),
                )
                .child(div().flex_none().opacity(if blocked { 0.5 } else { 1.0 }).child(toggle))
                .into_any_element(),
        )
    }

    /// `setMemberRole` (`{ parent }`), puis la famille se relit ; un refus se dit dans un avis.
    fn set_role(&mut self, user_id: String, parent: bool, cx: &mut Context<Self>) {
        *self.right_flips.entry(user_id.clone()).or_default() += 1;
        let client = engine::client(cx);
        cx.spawn(async move |page, cx| {
            let intent = FamilyServerIntent::ServerCall {
                name: "setMemberRole".to_owned(),
                params: BTreeMap::from([("userId".to_owned(), user_id)]),
                query: BTreeMap::new(),
                body: Some(json!({ "parent": parent })),
            };
            let done = client.ask(FamilyIntent::Server(Box::new(intent))).await;
            let _ = page.update(cx, |page, cx| {
                match done {
                    Ok(_) => toast::show(cx, t!("familyWeb:roles.saved")),
                    Err(refused) => toast::show(cx, super::own_pin::refusal_text(&refused.code)),
                }
                page.reload_family(cx);
            });
        })
        .detach();
    }
}
