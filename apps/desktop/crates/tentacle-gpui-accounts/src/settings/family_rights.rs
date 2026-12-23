//! Le DROIT d'un profil, sous sa ligne (`RightToggle.tsx`) : « Peut créer des invités » pour un
//! membre, « Peut demander des films » pour un invité. Le propriétaire l'allume ou l'éteint ; les
//! autres le LISENT (une coche et le libellé,
//! rien s'il n'est pas accordé). Le serveur reste seul juge : l'état montré est celui qu'il rend.
use std::collections::BTreeMap;

use gpui::{AnyElement, Context, IntoElement, px};
use serde_json::Value;
use tentacle_client::{FamilyIntent, FamilyServerIntent, ServerFamily};
use tentacle_gpui_kit::{Icon, engine, i18n, icon, theme};

use super::controls::toggle_switch;
use super::line::line;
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
    /// La ligne du droit de `profile` ; `None` : aucun droit à dire.
    pub(super) fn right_line(
        &self,
        found: &ServerFamily,
        profile: &Value,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let (right, granted) = right_of(profile)?;
        let user_id = profile["userId"].as_str()?.to_owned();
        let editable = found
            .reading
            .profiles
            .iter()
            .find(|reading| reading.user_id.eq_ignore_ascii_case(&user_id))
            .is_some_and(|reading| reading.actions.right == Some(right));
        let label = i18n::tr(&format!("family:rights.{right}"));
        let hint = i18n::tr(&format!("family:rights.{right}Hint"));
        if !editable {
            // Lu seulement : la coche dit que c'est accordé.
            let mark = icon(Icon::CheckBold, px(16.0), theme::palette().accent).into_any_element();
            return granted.then(|| line(label, Some(hint.into()), Some(mark)).into_any_element());
        }
        // Un identifiant PAR PROFIL (D-42) : partagé, l'état d'élément du kit l'était aussi.
        let id = if right == "createGuests" {
            format!("settings.family.right.member.{user_id}")
        } else {
            format!("settings.family.right.guest.{user_id}")
        };
        let toggle = toggle_switch(
            id,
            granted,
            0,
            cx.listener(move |page, _, _, cx| page.flip_right(user_id.clone(), right, !granted, cx)),
        );
        Some(line(label, Some(hint.into()), Some(toggle.into_any_element())).into_any_element())
    }

    /// La famille se relit (après un geste).
    pub(super) fn reload_family(&mut self, cx: &mut Context<Self>) {
        self.docs
            .family
            .reload(cx, |page| &mut page.docs.family, super::family_card::read_family);
    }

    /// Le geste part au serveur (`setMemberRights` / `setGuestRights`), puis la famille se relit.
    fn flip_right(&mut self, user_id: String, right: &'static str, next: bool, cx: &mut Context<Self>) {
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
