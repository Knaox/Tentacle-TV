//! La rubrique « Famille » de la fiche des droits (`AccountFamilyRightsGroup.tsx`,
//! `CreationRightField.tsx`, serveur `family.creationRights`), après « Gestion » : les droits de
//! création du compte — créer une famille, créer des profils invités, et autoriser ses invités à
//! demander des films —, chacun « Par défaut », « Permis » ou « Refusé », ce qui en vaut, sa place
//! dans une famille, et « Restreint par la famille de … ». Tentacle les garde ; les règles sont
//! celles du moteur (`user_family_rights`).
use gpui::{AnyElement, Context, Div, IntoElement, ParentElement, Styled, div, px};
use serde_json::{Value, json};
use tentacle_client::user_family_rights as rules;
use tentacle_gpui_kit::{Icon, i18n, t};

use super::UserSheet;
use super::bodies::body;
use super::extras::{Extra, Kind};
use super::rows::{choice_row, labelled, note, quiet, right_error};

fn words(key: &str) -> String {
    t!(&format!("familyWeb:accountRights.{key}"))
}

impl UserSheet {
    /// L'état de la rubrique en une ligne : ce qui vaut pour chaque droit, ou la phrase d'attente.
    pub(super) fn family_summary(&self, guest_requests_admin: bool) -> String {
        match &self.family {
            Extra::Ready { dto, .. } => rules::family_rights_summary(dto, guest_requests_admin)
                .into_iter()
                .map(|part| {
                    let mut values: Vec<(&str, String)> = part.values;
                    if let Some(value) = part.value_key {
                        values.push(("value", words(value)));
                    }
                    i18n::tr_with(&format!("familyWeb:accountRights.{}", part.key), &values)
                })
                .collect::<Vec<_>>()
                .join(" · "),
            Extra::Failed => words("loadError"),
            _ => words("description"),
        }
    }

    pub(super) fn family_body(&self, guest_requests_admin: bool, cx: &mut Context<Self>) -> Div {
        let Some(dto) = self.family.dto() else {
            return body().child(quiet(words(if matches!(self.family, Extra::Failed) {
                "loadError"
            } else {
                "description"
            })));
        };
        let place = rules::family_place(dto)
            .map(|(key, owner)| {
                format!(
                    " {}",
                    i18n::tr_with(&format!("familyWeb:accountRights.{key}"), &[("owner", owner)])
                )
            })
            .unwrap_or_default();
        let mut out = body().child(quiet(format!("{}{place}", words("description"))));
        if let Some(owner) = rules::restricted_by(dto) {
            out = out.child(note(
                Icon::ShieldCheck,
                t!("familyWeb:accountRights.restrictedBy", owner = owner),
                false,
            ));
        }
        if rules::is_editable(dto) {
            for right in rules::right_keys_of(dto, guest_requests_admin) {
                out = out.child(self.creation_right(dto, right, cx));
            }
        }
        out
    }

    /// Un droit de création en trois boutons radio expliqués ; sous le titre : ce qui vaut, et
    /// pourquoi quand ce n'est pas le réglage qui décide. Le choix s'écrit aussitôt.
    fn creation_right(&self, dto: &Value, right: &'static str, cx: &mut Context<Self>) -> Div {
        let current = rules::right_value(dto, right).to_owned();
        let pending = self.family.pending();
        let yes_no = words(if rules::inherit_value(dto, right) { "yes" } else { "no" });
        let mut verdict = words(if rules::is_allowed(dto, right) {
            "allowed"
        } else {
            "denied"
        });
        if let Some(why) = rules::creation_note(dto, right) {
            verdict = format!("{verdict} · {}", words(why));
        }
        let choices: Vec<AnyElement> = rules::CREATION_RIGHT_VALUES
            .into_iter()
            .map(|value| {
                let said = |key: &str| {
                    if value == "inherit" {
                        i18n::tr_with(&format!("familyWeb:accountRights.{key}"), &[("value", yes_no.clone())])
                    } else {
                        words(key)
                    }
                };
                choice_row(
                    format!("right-family-{right}-{value}"),
                    said(value),
                    said(&format!("{value}Detail")),
                    current == value,
                    pending,
                    cx.listener(move |sheet, _, _, cx| sheet.write_extra(Kind::Family, right, json!(value), cx)),
                )
                .into_any_element()
            })
            .collect();
        labelled(words(right), verdict)
            .child(div().mt(px(8.0)).flex().flex_col().gap(px(4.0)).children(choices))
            .children(right_error(self.family.failed(right).then(|| words("saveError"))))
    }
}
