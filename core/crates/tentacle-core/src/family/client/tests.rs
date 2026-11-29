//! Ce que Réglages › Famille offre, face aux cas communs écrits par le
//! TypeScript (`familyClient.parity.test.ts`).

use serde::Deserialize;
use serde_json::{Value, json as value};

use super::*;
use crate::family::picker::PickerListing;
use crate::family::prompts_reset::*;
use crate::family::testing::{assert_parity, json};
use crate::parity;

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
enum Op {
    Overview {
        overview: FamilyOverview,
        viewer_user_id: Option<String>,
        #[serde(default)]
        guest_requests: Option<bool>,
        capabilities: Vec<String>,
        now: i64,
    },
    NoOverview {
        now: i64,
    },
    Gesture {
        code: Option<String>,
    },
    Summary {
        profile: FamilyProfile,
        #[serde(default)]
        libraries: Option<FamilyLibraries>,
        #[serde(default)]
        family: Option<FamilyFeature>,
    },
    MaxRating {
        wanted: Option<i64>,
        ceiling: Option<i64>,
    },
    Poster {
        incoming: Vec<IncomingInvitation>,
        dismissed: Vec<String>,
        requested_id: Option<String>,
        now: i64,
    },
    PosterRequest {
        #[serde(rename = "type")]
        kind: String,
        #[serde(default)]
        ref_id: Option<String>,
    },
    Candidate {
        #[serde(default)]
        status: Option<String>,
    },
    FaceColor {
        active_color: Option<String>,
        #[serde(default)]
        listing: Option<PickerListing>,
        #[serde(default)]
        overview: Option<FaceOverview>,
        account_id: Option<String>,
    },
    ColorStops {
        color: String,
    },
    PromptsReset {
        stored: Option<String>,
        user_id: Option<String>,
        reset_at: Option<String>,
    },
}

/// La vue d'ensemble réduite à ce que la couleur du visage en lit.
#[derive(Deserialize)]
struct FaceOverview {
    family: Option<FaceFamily>,
}

#[derive(Deserialize)]
struct FaceFamily {
    profiles: Vec<Value>,
}

/// Une vue d'ensemble complète à partir de ses seuls profils.
fn overview_of(face: FaceOverview) -> FamilyOverview {
    let family = face.family.map(|family| {
        let profiles: Vec<Value> = family
            .profiles
            .into_iter()
            .map(|mut profile| {
                profile["kind"] = value!("member");
                profile
            })
            .collect();
        value!({
            "role": "owner", "owner": { "userId": "x", "name": "x" }, "profiles": profiles,
            "rights": { "manageMembers": true, "createGuests": true, "manageGuests": "all" },
        })
    });
    serde_json::from_value(value!({
        "account": { "reviewAccount": false, "personalSession": true }, "switches": { "families": true, "guests": true }, "family": family,
    }))
    .expect("une vue d'ensemble")
}

fn run(op: Op) -> Value {
    match op {
        Op::Overview {
            overview,
            viewer_user_id,
            guest_requests,
            capabilities,
            now,
        } => {
            let viewer = viewer_user_id.as_deref();
            let profiles = overview
                .family
                .as_ref()
                .map(|family| family.profiles.clone())
                .unwrap_or_default();
            value!({
                "manages": session_manages(&overview.account),
                "actions": family_actions(&overview),
                "ownerActions": owner_actions(&overview),
                "counts": family_counts(&overview),
                "ownedCounts": owned_counts(&overview),
                "viewerRole": family_viewer_role(&overview),
                "ownerName": family_owner_name(&overview),
                "growth": family_growth(&overview),
                "entryShown": family_entry_shown(Some(&overview), now),
                "answerable": answerable_invitations(&overview).iter().map(|invitation| &invitation.id).collect::<Vec<_>>(),
                "mayGrant": may_grant_guest_requests(&overview, guest_requests),
                "profiles": profiles.iter().map(|profile| {
                    let editing = family_simple_editing(&overview, profile, viewer, &capabilities, guest_requests);
                    value!({
                        "own": is_own_profile(profile, viewer),
                        "parent": is_family_parent(profile),
                        "restricted": has_parental_control(profile),
                        "canRequest": guest_can_request(profile),
                        "actions": profile_actions(&overview, profile, viewer, guest_requests),
                        "roles": profile_role_actions(&overview, profile, viewer),
                        "offer": prompts_reset_offer(&overview, profile, viewer),
                        "kinds": edited_summary_kinds(&editing),
                        "editing": editing,
                    })
                }).collect::<Vec<_>>(),
            })
        }
        Op::NoOverview { now } => value!({ "shown": family_entry_shown(None, now), "answerable": 0 }),
        Op::Gesture { code } => json(family_gesture_exists(code.as_deref())),
        Op::Summary {
            profile,
            libraries,
            family,
        } => json(family_rights_summary(&profile, libraries.as_ref(), family.as_ref())),
        Op::MaxRating { wanted, ceiling } => json(effective_max_rating(wanted, ceiling)),
        Op::Poster {
            incoming,
            dismissed,
            requested_id,
            now,
        } => json(
            pick_poster_invitation(&incoming, now, &dismissed, requested_id.as_deref())
                .map(|invitation| &invitation.id),
        ),
        Op::PosterRequest { kind, ref_id } => json(family_poster_request_of(&kind, ref_id.as_deref())),
        Op::Candidate { status } => json(candidate_view(status.as_deref())),
        Op::FaceColor {
            active_color,
            listing,
            overview,
            account_id,
        } => {
            let overview = overview.map(overview_of);
            json(face_color_of(
                active_color.as_deref(),
                listing.as_ref(),
                overview.as_ref(),
                account_id.as_deref(),
            ))
        }
        Op::ColorStops { color } => json(profile_color_stops(&color)),
        Op::PromptsReset {
            stored,
            user_id,
            reset_at,
        } => {
            let (stored, user_id, reset_at) = (stored.as_deref(), user_id.as_deref(), reset_at.as_deref());
            let seen = parse_prompts_reset_seen(stored);
            let seen_at = user_id
                .filter(|id| !id.is_empty())
                .and_then(|id| seen.iter().find(|(known, _)| known == id))
                .map(|(_, at)| at.as_str());
            let with = with_prompts_reset_seen(&seen, user_id.unwrap_or("x"), reset_at.unwrap_or("y"));
            value!({
                "due": prompts_reset_due(reset_at, seen_at),
                "pending": prompts_reset_pending(stored, user_id, reset_at),
                "honored": honor_prompts_reset(stored, user_id, reset_at),
                "with": crate::accounts::js_object::js_order(with),
                "seen": seen,
            })
        }
    }
}

#[test]
fn matches_the_typescript_rules_on_the_shared_cases() {
    let cases = parity::load::<Op, Value>("family/client.cases.json");
    assert!(cases.len() >= 250, "le jeu de cas communs est trop mince");
    for case in cases {
        assert_parity(&run(case.input), &case.expected, &case.name);
    }
}

/// Une famille de deux (le propriétaire et un membre), sous la limite que dit le serveur.
fn pair_under(limits: Option<Value>) -> FamilyOverview {
    let mut overview = value!({
        "account": { "reviewAccount": false, "personalSession": true, "canOwn": true },
        "switches": { "families": true, "guests": true },
        "family": {
            "role": "owner", "owner": { "userId": "a", "name": "A" },
            "profiles": [{ "userId": "a", "kind": "owner" }, { "userId": "b", "kind": "member" }],
            "rights": { "manageMembers": true, "createGuests": true, "manageGuests": "all" },
        },
    });
    if let Some(limits) = limits {
        overview["limits"] = limits;
    }
    serde_json::from_value(overview).expect("une vue d'ensemble")
}

#[test]
fn the_limit_set_by_the_administration_closes_the_family() {
    let free = super::family_actions(&pair_under(None));
    assert_eq!((free.invite, free.add_guest), (None, None));
    let full = super::family_actions(&pair_under(Some(value!({ "maxProfiles": 2, "maxGuests": 3 }))));
    assert_eq!(
        (full.invite, full.add_guest),
        (Some("family.full"), Some("family.full"))
    );
}
