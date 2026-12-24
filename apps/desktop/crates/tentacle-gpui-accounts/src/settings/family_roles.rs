//! Le rôle « Parent » d'un membre et l'entrée du contrôle parental (`ProfileRow.tsx`, serveur
//! 1.30.0) : « Parent » se coche sous la ligne d'un membre (le propriétaire, `manageRoles`), grisé
//! tant qu'il a un contrôle parental ; « Contrôle parental » ouvre le dialogue d'un invité (mêmes
//! droits que son code) ou d'un membre mineur (`manageMinors`). Les gestes permis viennent du moteur
//! (`ProfileReading.role_actions`, `actions.pin`) ; la session doit gérer (`sessionManages`).
//!
//! ⚠️ NON ÉPROUVÉ — à éprouver par Damien : aucune écriture n'est permise ici sur sa vraie famille.
use std::collections::BTreeMap;

use gpui::{AnyElement, Context, IntoElement, SharedString};
use serde_json::{Value, json};
use tentacle_client::{FamilyIntent, FamilyServerIntent, ServerFamily, ServerProfileReading};
use tentacle_gpui_kit::components::{Button, ButtonSize, Switch, toast};
use tentacle_gpui_kit::{engine, t};

use super::line::line;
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

/// Une limite est-elle posée sur ce profil ? PUR.
fn limited(profile: &Value) -> bool {
    let parental = &profile["parental"];
    let filled = |key: &str| parental[key].as_array().is_some_and(|list| !list.is_empty());
    parental["maxParentalRating"].is_number()
        || filled("blockUnratedItems")
        || filled("blockedTags")
        || filled("accessSchedules")
}

impl SettingsPage {
    /// « Contrôle parental » d'un invité ou d'un membre mineur, et « Régler ».
    pub(super) fn parental_line(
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
        let said = if limited(profile) {
            t!("mueSettings:family.parentalOn")
        } else {
            t!("mueSettings:family.parentalOff")
        };
        let page = cx.entity().downgrade();
        let profile = profile.clone();
        let button = Button::new(
            SharedString::from(format!("family-parental-{user_id}")),
            t!("mueSettings:family.set"),
        )
        .size(ButtonSize::Small)
        .on_click(move |_, _, cx| {
            super::parental::ParentalDialog::open(page.clone(), &profile, creator.clone(), member, cx)
        });
        Some(
            line(
                t!("familyWeb:parental.open"),
                Some(said.into()),
                Some(button.into_any_element()),
            )
            .into_any_element(),
        )
    }

    /// « Parent », pour un membre : l'interrupteur du propriétaire, sinon rien.
    pub(super) fn role_line(
        &self,
        found: &ServerFamily,
        profile: &Value,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let reading = reading(found, profile)?;
        if !manages(found) || !reading.role_actions.role {
            return None;
        }
        let parent = reading.parent;
        let blocked = reading.role_actions.role_blocked_by_parental;
        let user_id = reading.user_id.clone();
        let toggle = Switch::new(
            SharedString::from(format!("settings.family.role.parent.{user_id}")),
            parent,
        )
        .disabled(blocked)
        .on_change({
            let page = cx.entity().downgrade();
            move |on, _, cx| {
                page.update(cx, |page, cx| page.set_role(user_id.clone(), on, cx)).ok();
            }
        });
        let hint = if blocked {
            t!("familyWeb:roles.parentBlocked")
        } else {
            t!("familyWeb:roles.parentHint")
        };
        Some(
            line(
                t!("familyWeb:roles.parent"),
                Some(hint.into()),
                Some(toggle.into_any_element()),
            )
            .into_any_element(),
        )
    }

    /// `setMemberRole` (`{ parent }`), puis la famille se relit ; un refus se dit dans un avis.
    fn set_role(&mut self, user_id: String, parent: bool, cx: &mut Context<Self>) {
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
                    Err(refused) => toast::failed(cx, super::own_pin::refusal_text(&refused.code)),
                }
                page.reload_family(cx);
            });
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::limited;

    #[test]
    fn a_limit_is_said_only_when_there_is_one() {
        assert!(!limited(&json!({})));
        assert!(!limited(
            &json!({ "parental": { "maxParentalRating": null, "blockedTags": [] } })
        ));
        assert!(limited(&json!({ "parental": { "maxParentalRating": 12 } })));
        assert!(limited(&json!({ "parental": { "accessSchedules": [{}] } })));
    }
}
