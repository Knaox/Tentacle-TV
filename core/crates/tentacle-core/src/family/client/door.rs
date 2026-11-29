//! Réglages › Famille par la PORTE : la vue d'ensemble du serveur entre, ce
//! que l'écran offre sort — pour la famille, et pour chacun de ses profils.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::actions::{
    OwnedCounts, OwnerActions, ProfileActions, family_actions, family_counts, family_owner_name, family_viewer_role,
    guest_can_request, is_own_profile, profile_actions, session_manages,
};
use super::invitations::{CandidateView, candidate_view, pick_poster_invitation, profile_color_stops};
use super::offers::{
    FamilyGrowth, ProfileRoleActions, answerable_invitations, face_color_of, family_entry_shown, family_growth,
    has_parental_control, is_family_parent, profile_role_actions, prompts_reset_offer,
};
use super::summary::{
    FamilyFeature, FamilyLibraries, FamilyRightsSummary, FamilySimpleEditing, edited_summary_kinds,
    family_rights_summary, family_simple_editing,
};
use super::types::{FamilyOverview, FamilyProfile, IncomingInvitation};
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::family::candidates::{FamilyCandidate, FamilyCandidateOptions, FamilyCandidateSource, family_candidates};
use crate::family::picker::PickerListing;
use crate::family::prompts_reset::{
    PROMPTS_RESET_SEEN_KEY, PromptsResetHonored, honor_prompts_reset, prompts_reset_pending,
};
use crate::host::HostError;

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum FamilyClientIntent {
    /// Ce que Réglages › Famille offre, d'après `GET /api/family`.
    Overview {
        /// La réponse du serveur ; absente : il n'a pas de Famille.
        overview: Option<FamilyOverview>,
        /// Le compte de la session (celui du PROFIL, depuis un profil).
        viewer_user_id: Option<String>,
        /// `features.family.guestRequests` du serveur.
        #[serde(default)]
        #[ts(optional)]
        guest_requests: Option<bool>,
        /// Les capacités que le serveur déclare.
        #[serde(default)]
        capabilities: Vec<String>,
    },
    /// `familyRightsSummary` : ce qu'un profil peut, en lignes.
    RightsSummary {
        profile: FamilyProfile,
        #[serde(default)]
        #[ts(optional)]
        libraries: Option<FamilyLibraries>,
        #[serde(default)]
        #[ts(optional)]
        family: Option<FamilyFeature>,
    },
    /// `pickPosterInvitation` : l'affiche d'invitation à montrer.
    Poster {
        incoming: Vec<IncomingInvitation>,
        #[serde(default)]
        dismissed: Vec<String>,
        #[serde(default)]
        requested_id: Option<String>,
    },
    /// `familyCandidates` (règle du serveur) : les comptes à proposer, triés.
    Candidates {
        users: Vec<FamilyCandidateSource>,
        options: FamilyCandidateOptions,
    },
    /// `candidateView` : un candidat s'invite-t-il ?
    Candidate {
        #[serde(default)]
        status: Option<String>,
    },
    /// `faceColorOf` : la couleur du visage du compte ou du profil.
    FaceColor {
        active_color: Option<String>,
        #[serde(default)]
        #[ts(optional)]
        listing: Option<PickerListing>,
        #[serde(default)]
        #[ts(optional)]
        overview: Option<FamilyOverview>,
        account_id: Option<String>,
    },
    /// « Reproposer le code PIN et la photo » : honorer la demande du serveur
    /// (`honor` — la mémoire de l'appareil est tenue par le cœur), ou seulement
    /// dire si elle reste à honorer.
    PromptsReset {
        user_id: Option<String>,
        reset_at: Option<String>,
        #[serde(default)]
        honor: bool,
    },
}

/// Ce que l'écran offre pour UN profil de la famille.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct ProfileReading {
    pub user_id: String,
    pub own: bool,
    pub parent: bool,
    pub has_parental_control: bool,
    pub can_request: bool,
    pub actions: ProfileActions,
    pub role_actions: ProfileRoleActions,
    /// `pinAndPhoto`, `photo`, ou rien.
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub prompts_reset_offer: Option<crate::wire::FixedStr>,
    pub simple_editing: FamilySimpleEditing,
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub edited_summary_kinds: Vec<&'static str>,
}

/// Ce que Réglages › Famille offre.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FamilyReading {
    /// L'entrée « Famille » se montre.
    pub entry_shown: bool,
    pub manages: bool,
    /// `owner`, `member` ou `none`.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub viewer_role: crate::wire::FixedStr,
    pub owner_name: Option<String>,
    pub counts: OwnedCounts,
    pub actions: OwnerActions,
    pub growth: FamilyGrowth,
    /// Les invitations auxquelles on peut répondre (leurs identifiants).
    pub answerable_invitations: Vec<String>,
    pub profiles: Vec<ProfileReading>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FaceColorReading {
    pub color: Option<String>,
    /// Les deux arrêts de son dégradé.
    #[serde(default, deserialize_with = "crate::wire::fixed")]
    pub stops: Option<[&'static str; 2]>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum FamilyClientAnswer {
    /// Rien : le serveur n'a pas de Famille.
    Overview(Option<Box<FamilyReading>>),
    RightsSummary(FamilyRightsSummary),
    /// L'identifiant de l'invitation à afficher, ou rien.
    Poster(Option<String>),
    Candidates(Vec<FamilyCandidate>),
    Candidate(CandidateView),
    FaceColor(FaceColorReading),
    PromptsReset(PromptsResetHonored),
}

pub(crate) fn reading(
    overview: &FamilyOverview,
    viewer: Option<&str>,
    guest_requests: Option<bool>,
    capabilities: &[String],
    now: i64,
) -> FamilyReading {
    let profiles = overview
        .family
        .as_ref()
        .map(|family| family.profiles.as_slice())
        .unwrap_or_default();
    FamilyReading {
        entry_shown: family_entry_shown(Some(overview), now),
        manages: session_manages(&overview.account),
        viewer_role: family_viewer_role(overview),
        owner_name: family_owner_name(overview).map(str::to_owned),
        counts: family_counts(overview),
        actions: family_actions(overview),
        growth: family_growth(overview),
        answerable_invitations: answerable_invitations(overview)
            .iter()
            .map(|invitation| invitation.id.clone())
            .collect(),
        profiles: profiles
            .iter()
            .map(|profile| {
                let simple_editing = family_simple_editing(overview, profile, viewer, capabilities, guest_requests);
                ProfileReading {
                    user_id: profile.user_id.clone(),
                    own: is_own_profile(profile, viewer),
                    parent: is_family_parent(profile),
                    has_parental_control: has_parental_control(profile),
                    can_request: guest_can_request(profile),
                    actions: profile_actions(overview, profile, viewer, guest_requests),
                    role_actions: profile_role_actions(overview, profile, viewer),
                    prompts_reset_offer: prompts_reset_offer(overview, profile, viewer),
                    edited_summary_kinds: edited_summary_kinds(&simple_editing),
                    simple_editing,
                }
            })
            .collect(),
    }
}

pub async fn handle_client(context: &CoreContext, intent: FamilyClientIntent) -> Result<FamilyClientAnswer, Refusal> {
    let now = context.now_ms();
    Ok(match intent {
        FamilyClientIntent::Overview {
            overview,
            viewer_user_id,
            guest_requests,
            capabilities,
        } => FamilyClientAnswer::Overview(overview.map(|overview| {
            Box::new(reading(
                &overview,
                viewer_user_id.as_deref(),
                guest_requests,
                &capabilities,
                now,
            ))
        })),
        FamilyClientIntent::RightsSummary {
            profile,
            libraries,
            family,
        } => FamilyClientAnswer::RightsSummary(family_rights_summary(&profile, libraries.as_ref(), family.as_ref())),
        FamilyClientIntent::Poster {
            incoming,
            dismissed,
            requested_id,
        } => FamilyClientAnswer::Poster(
            pick_poster_invitation(&incoming, now, &dismissed, requested_id.as_deref())
                .map(|invitation| invitation.id.clone()),
        ),
        FamilyClientIntent::Candidates { users, options } => {
            FamilyClientAnswer::Candidates(family_candidates(context, &users, &options).await?)
        }
        FamilyClientIntent::Candidate { status } => FamilyClientAnswer::Candidate(candidate_view(status.as_deref())),
        FamilyClientIntent::FaceColor {
            active_color,
            listing,
            overview,
            account_id,
        } => {
            let color = face_color_of(
                active_color.as_deref(),
                listing.as_ref(),
                overview.as_ref(),
                account_id.as_deref(),
            );
            FamilyClientAnswer::FaceColor(FaceColorReading {
                stops: color.map(profile_color_stops),
                color: color.map(str::to_owned),
            })
        }
        FamilyClientIntent::PromptsReset {
            user_id,
            reset_at,
            honor,
        } => {
            let kept = &context.services.store;
            let host = |error: HostError| Refusal(error.code());
            let stored = kept.get(PROMPTS_RESET_SEEN_KEY).await.map_err(host)?;
            let (stored, user_id, reset_at) = (stored.as_deref(), user_id.as_deref(), reset_at.as_deref());
            if !honor {
                return Ok(FamilyClientAnswer::PromptsReset(PromptsResetHonored {
                    due: prompts_reset_pending(stored, user_id, reset_at),
                    stored: None,
                }));
            }
            let honored = honor_prompts_reset(stored, user_id, reset_at);
            if let Some(text) = honored.stored.as_deref() {
                kept.set(PROMPTS_RESET_SEEN_KEY, text).await.map_err(host)?;
            }
            FamilyClientAnswer::PromptsReset(honored)
        }
    })
}
