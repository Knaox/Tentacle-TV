//! ADMIN › INVITATIONS — la liste telle que la page la montre : le STATUT de
//! chaque invitation (la règle même du serveur à l'inscription) et le LIEN à
//! envoyer. Portage de `packages/shared/src/adminInvites/invites.ts`
//! (`inviteStatus`, `buildInviteUrl`) ; la lecture passe par `admin.call`.
//!
//! L'origine du lien est l'adresse PUBLIQUE du serveur quand elle est connue
//! (`/api/admin/public-url` → `effectiveUrl`), sinon celle par laquelle la
//! session lui parle — jamais l'origine de l'application (sur le bureau, elle
//! ne mène nulle part).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::call::{CallMethod, admin_call};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::family::iso_date::js_date_parse;
use crate::text::encode_uri_component;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminInviteStatus")]
pub enum InviteStatus {
    Active,
    Expired,
    Exhausted,
}

/// Le statut à l'instant `now` (ms). Épuisée l'emporte sur expirée : elle a
/// servi jusqu'au bout, c'est ce qui la décrit le mieux. Règle PURE.
pub fn invite_status(max_uses: i64, current_uses: i64, expires_at: Option<&str>, now: i64) -> InviteStatus {
    if current_uses >= max_uses {
        return InviteStatus::Exhausted;
    }
    match expires_at.and_then(js_date_parse) {
        Some(expiry) if expiry < now => InviteStatus::Expired,
        _ => InviteStatus::Active,
    }
}

/// Le lien que reçoit la personne invitée : la page d'inscription du serveur, clé pré-remplie. Règle PURE.
pub fn build_invite_url(base: &str, key: &str) -> String {
    format!(
        "{}/register?invite={}",
        base.trim_end_matches('/'),
        encode_uri_component(key)
    )
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminInviteCard")]
pub struct InviteCard {
    pub id: String,
    pub key: String,
    pub status: InviteStatus,
    #[ts(type = "number")]
    pub max_uses: i64,
    #[ts(type = "number")]
    pub current_uses: i64,
    /// `null` : n'expire pas.
    pub expires_at: Option<String>,
    pub created_at: Option<String>,
    pub created_by: Option<String>,
    /// Les comptes créés avec elle.
    pub used_by: Vec<String>,
    /// Les mêmes, avec leur identifiant Jellyfin (sa photo) et la date d'inscription.
    pub usages: Vec<InviteUsage>,
    pub url: String,
}

/// Un compte ouvert avec une invitation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminInviteUsage")]
pub struct InviteUsage {
    pub username: String,
    /// `null` : serveur d'avant 1.19.3 (l'initiale remplace la photo).
    pub jellyfin_user_id: Option<String>,
    pub used_at: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "AdminInvitesView")]
pub struct InvitesView {
    pub invites: Vec<InviteCard>,
    /// L'origine des liens.
    pub link_base: String,
}

fn text(value: &Value, key: &str) -> Option<String> {
    value.get(key).and_then(Value::as_str).map(str::to_owned)
}

/// Les cartes, d'après la réponse du serveur. Règle PURE.
pub fn invites_view(list: &Value, link_base: &str, now: i64) -> InvitesView {
    let invites = list.as_array().into_iter().flatten().filter_map(|invite| {
        let key = text(invite, "key")?;
        let max_uses = invite.get("maxUses").and_then(Value::as_i64).unwrap_or(1);
        let current_uses = invite.get("currentUses").and_then(Value::as_i64).unwrap_or(0);
        let expires_at = text(invite, "expiresAt");
        let usages: Vec<InviteUsage> = invite
            .get("usages")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|usage| {
                Some(InviteUsage {
                    username: text(usage, "username")?,
                    jellyfin_user_id: text(usage, "jellyfinUserId"),
                    used_at: text(usage, "usedAt"),
                })
            })
            .collect();
        Some(InviteCard {
            id: text(invite, "id")?,
            status: invite_status(max_uses, current_uses, expires_at.as_deref(), now),
            url: build_invite_url(link_base, &key),
            key,
            max_uses,
            current_uses,
            expires_at,
            created_at: text(invite, "createdAt"),
            created_by: text(invite, "createdBy"),
            used_by: usages.iter().map(|usage| usage.username.clone()).collect(),
            usages,
        })
    });
    InvitesView {
        invites: invites.collect(),
        link_base: link_base.to_owned(),
    }
}

/// Lit les invitations et l'origine de leurs liens.
pub async fn read_invites(context: &CoreContext) -> Result<InvitesView, Refusal> {
    let list = admin_call(context, CallMethod::Get, "/api/invites", None).await?;
    let base = link_base(context).await;
    Ok(invites_view(&list, &base, context.now_ms()))
}

/// L'origine des liens : l'adresse publique, au mieux ; sans elle, l'adresse de la session.
async fn link_base(context: &CoreContext) -> String {
    let public = admin_call(context, CallMethod::Get, "/api/admin/public-url", None)
        .await
        .ok()
        .and_then(|answer| text(&answer, "effectiveUrl"))
        .map(|url| url.trim().trim_end_matches('/').to_owned())
        .filter(|url| !url.is_empty());
    let session = context.session.current().map(|session| session.view().server_url);
    public.or(session).unwrap_or_default()
}

/// Crée une invitation (`POST /api/invites`) : le lien prêt à envoyer.
pub async fn create_invite(
    context: &CoreContext,
    max_uses: u32,
    expires_in_hours: u32,
    locale: &str,
    tz: i32,
) -> Result<super::invites_page::InviteCreated, Refusal> {
    let body = serde_json::json!({ "maxUses": max_uses, "expiresInHours": expires_in_hours });
    let answer = admin_call(context, CallMethod::Post, "/api/invites", Some(&body)).await?;
    let base = link_base(context).await;
    super::invites_page::invite_created(&answer, &base, locale, tz).ok_or(Refusal("create_failed"))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{InviteStatus, build_invite_url, invite_status, invites_view};

    const NOW: i64 = 1_794_000_000_000;

    #[test]
    fn exhausted_wins_over_expired() {
        assert_eq!(invite_status(1, 0, None, NOW), InviteStatus::Active);
        assert_eq!(
            invite_status(1, 0, Some("2099-01-01T00:00:00.000Z"), NOW),
            InviteStatus::Active
        );
        assert_eq!(
            invite_status(1, 0, Some("2020-01-01T00:00:00.000Z"), NOW),
            InviteStatus::Expired
        );
        assert_eq!(
            invite_status(2, 2, Some("2020-01-01T00:00:00.000Z"), NOW),
            InviteStatus::Exhausted
        );
        assert_eq!(invite_status(1, 3, None, NOW), InviteStatus::Exhausted);
    }

    #[test]
    fn the_link_is_built_on_the_public_origin() {
        // Les cas de `invites.test.ts`.
        assert_eq!(
            build_invite_url("https://tv.example.com", "a1b2c3"),
            "https://tv.example.com/register?invite=a1b2c3"
        );
        assert_eq!(
            build_invite_url("https://tv.example.com/", "a1b2c3"),
            "https://tv.example.com/register?invite=a1b2c3"
        );
        assert_eq!(
            build_invite_url("https://tv.example.com", "a b&c"),
            "https://tv.example.com/register?invite=a%20b%26c"
        );
    }

    #[test]
    fn the_cards_say_status_uses_and_who_joined() {
        let list = json!([
            { "id": "1", "key": "abc", "maxUses": 2, "currentUses": 1, "expiresAt": null, "createdAt": "2026-11-01T10:00:00.000Z",
              "createdBy": "Knaoxadmin", "usages": [{ "username": "Léa", "usedAt": "2026-11-02T10:00:00.000Z" }] },
            { "id": "2", "maxUses": 1 }
        ]);
        let view = invites_view(&list, "https://tv.example.com", NOW);
        // Une entrée sans clé n'est pas une invitation.
        assert_eq!(view.invites.len(), 1);
        let card = &view.invites[0];
        assert_eq!(card.status, InviteStatus::Active);
        assert_eq!(card.used_by, vec!["Léa".to_owned()]);
        assert_eq!(card.url, "https://tv.example.com/register?invite=abc");
    }
}
