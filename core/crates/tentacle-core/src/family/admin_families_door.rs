//! Admin › Famille › « Familles du serveur » : les GESTES, par le nom de leur route
//! (`FAMILY_ROUTES`, appelant `admin`) — chacun rend la liste relue. Les règles et les vues :
//! `admin_families.rs`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ts_rs::TS;

use super::admin_families::{
    ADMIN_FAMILIES_CAPABILITY, AdminFamiliesView, AdminFamilyCandidate, AdminMemberDraft, AdminMemberRole,
    candidates_of, families_view,
};
use super::server::call;
use crate::context::CoreContext;
use crate::door::Refusal;

/// Les gestes de l'écran (chacun rend la liste relue, sauf les candidats).
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum AdminFamiliesIntent {
    /// La liste ; `None` : le serveur ne sait pas composer une famille.
    AdminFamilies,
    AdminFamilyCandidates {
        #[serde(default)]
        query: String,
    },
    AdminCreateFamily {
        owner_user_id: String,
        members: Vec<AdminMemberDraft>,
    },
    AdminAddFamilyMember {
        family_id: String,
        member: AdminMemberDraft,
    },
    AdminSetFamilyMember {
        family_id: String,
        user_id: String,
        #[serde(default)]
        role: Option<AdminMemberRole>,
        #[serde(default)]
        create_guests: Option<bool>,
    },
    AdminRemoveFamilyMember {
        family_id: String,
        user_id: String,
    },
    AdminDissolveFamily {
        family_id: String,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum AdminFamiliesAnswer {
    AdminFamilies(Option<Box<AdminFamiliesView>>),
    AdminFamilyCandidates(Vec<AdminFamilyCandidate>),
    /// Un geste a abouti : la liste relue.
    AdminCreateFamily(Box<AdminFamiliesView>),
    AdminAddFamilyMember(Box<AdminFamiliesView>),
    AdminSetFamilyMember(Box<AdminFamiliesView>),
    AdminRemoveFamilyMember(Box<AdminFamiliesView>),
    AdminDissolveFamily(Box<AdminFamiliesView>),
}

impl AdminFamiliesAnswer {
    /// La liste relue par un geste ; `None` : ce n'est pas la réponse d'un geste.
    pub fn changed(self) -> Option<AdminFamiliesView> {
        match self {
            Self::AdminCreateFamily(view)
            | Self::AdminAddFamilyMember(view)
            | Self::AdminSetFamilyMember(view)
            | Self::AdminRemoveFamilyMember(view)
            | Self::AdminDissolveFamily(view) => Some(*view),
            Self::AdminFamilies(_) | Self::AdminFamilyCandidates(_) => None,
        }
    }
}

fn role_key(role: AdminMemberRole) -> &'static str {
    match role {
        AdminMemberRole::Member => "member",
        AdminMemberRole::Parent => "parent",
    }
}

fn member_body(member: &AdminMemberDraft) -> Value {
    json!({ "userId": member.user_id, "role": role_key(member.role), "createGuests": member.create_guests })
}

async fn gesture(
    context: &CoreContext,
    name: &str,
    params: &[(&str, &str)],
    body: Option<Value>,
) -> Result<(), Refusal> {
    let params: BTreeMap<String, String> = params
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect();
    call(context, name, &params, &BTreeMap::new(), body.as_ref())
        .await
        .map(drop)
}

async fn listing(context: &CoreContext) -> Result<AdminFamiliesView, Refusal> {
    let raw = call(context, "adminFamilies", &BTreeMap::new(), &BTreeMap::new(), None).await?;
    Ok(families_view(&raw))
}

pub async fn handle_admin_families(
    context: &CoreContext,
    intent: AdminFamiliesIntent,
) -> Result<AdminFamiliesAnswer, Refusal> {
    use AdminFamiliesIntent as I;
    if !context.capabilities.server_has(ADMIN_FAMILIES_CAPABILITY) {
        return match intent {
            I::AdminFamilies => Ok(AdminFamiliesAnswer::AdminFamilies(None)),
            _ => Err(Refusal("not_available")),
        };
    }
    match intent {
        I::AdminFamilies => Ok(AdminFamiliesAnswer::AdminFamilies(Some(Box::new(
            listing(context).await?,
        )))),
        I::AdminFamilyCandidates { query } => {
            let query = BTreeMap::from([("q".to_owned(), query.trim().to_owned())]);
            let raw = call(context, "adminFamilyCandidates", &BTreeMap::new(), &query, None).await?;
            Ok(AdminFamiliesAnswer::AdminFamilyCandidates(candidates_of(&raw)))
        }
        I::AdminCreateFamily { owner_user_id, members } => {
            let body =
                json!({ "ownerUserId": owner_user_id, "members": members.iter().map(member_body).collect::<Vec<_>>() });
            gesture(context, "adminCreateFamily", &[], Some(body)).await?;
            Ok(AdminFamiliesAnswer::AdminCreateFamily(Box::new(
                listing(context).await?,
            )))
        }
        I::AdminAddFamilyMember { family_id, member } => {
            gesture(
                context,
                "adminAddFamilyMember",
                &[("familyId", &family_id)],
                Some(member_body(&member)),
            )
            .await?;
            Ok(AdminFamiliesAnswer::AdminAddFamilyMember(Box::new(
                listing(context).await?,
            )))
        }
        I::AdminSetFamilyMember {
            family_id,
            user_id,
            role,
            create_guests,
        } => {
            let mut body = json!({});
            if let Some(role) = role {
                body["role"] = json!(role_key(role));
            }
            if let Some(create_guests) = create_guests {
                body["createGuests"] = json!(create_guests);
            }
            let params = [("familyId", family_id.as_str()), ("userId", user_id.as_str())];
            gesture(context, "adminSetFamilyMember", &params, Some(body)).await?;
            Ok(AdminFamiliesAnswer::AdminSetFamilyMember(Box::new(
                listing(context).await?,
            )))
        }
        I::AdminRemoveFamilyMember { family_id, user_id } => {
            let params = [("familyId", family_id.as_str()), ("userId", user_id.as_str())];
            gesture(context, "adminRemoveFamilyMember", &params, None).await?;
            Ok(AdminFamiliesAnswer::AdminRemoveFamilyMember(Box::new(
                listing(context).await?,
            )))
        }
        I::AdminDissolveFamily { family_id } => {
            gesture(context, "adminDissolveFamily", &[("familyId", &family_id)], None).await?;
            Ok(AdminFamiliesAnswer::AdminDissolveFamily(Box::new(
                listing(context).await?,
            )))
        }
    }
}
