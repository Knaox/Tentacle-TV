//! La page « Famille » AVEC un serveur Tentacle : `GET /api/family`, et ce que les règles clientes en
//! offrent. Un geste que l'administration ou le rôle refuse n'existe pas ici : ni bouton grisé, ni
//! « Créez votre famille ».

use serde_json::Value;

use super::super::client::{
    FamilyFeature, FamilyOverview, FamilyProfile, answerable_invitations, family_actions, family_counts,
    family_entry_shown, family_growth, family_simple_editing, is_own_profile, pick_poster_invitation, profile_actions,
    profile_color_stops,
};
use super::super::contract::{FamilyProfileKind, FamilyRole};
use super::super::iso_date::js_date_parse;
use super::super::protocol::family_error_key;
use super::super::server::{call_route, server_family_limits};
use super::{
    FamilyCaption, FamilyGrowthOffer, FamilyInvitationReceived, FamilyInvitationSent, FamilyOwnPin, FamilyPage,
    FamilyPagePerson, FamilyPlaces, photo_url,
};
use crate::context::CoreContext;
use crate::door::Refusal;

/// La réponse du serveur, telle quelle et lue. Rien : un serveur d'avant la Famille.
pub(super) async fn overview_of(context: &CoreContext) -> Result<Option<(Value, FamilyOverview)>, Refusal> {
    let raw = match call_route(context, "overview", &[], &[], None).await {
        Ok(raw) => raw,
        Err(Refusal("server_not_found")) => return Ok(None),
        Err(refusal) => return Err(refusal),
    };
    let overview = serde_json::from_value(raw.clone()).map_err(|_| Refusal("server_unreadable"))?;
    Ok(Some((raw, overview)))
}

/// `features.family` de la configuration du serveur (« peut demander » a-t-il un sens ici ?).
pub(super) async fn family_feature(context: &CoreContext) -> Option<FamilyFeature> {
    let config: Value = context.tentacle().ok()?.get("/api/config").await.ok()?;
    serde_json::from_value(config.pointer("/features/family")?.clone()).ok()
}

fn text<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str)
}

fn moment(value: &Value, key: &str) -> Option<i64> {
    text(value, key).and_then(js_date_parse)
}

fn array<'a>(value: &'a Value, pointer: &str) -> &'a [Value] {
    value
        .pointer(pointer)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

/// Le mot sous le nom : sa limite d'âge s'il en a une, sinon sa place.
fn caption_of(profile: &FamilyProfile) -> FamilyCaption {
    let wanted = profile.parental.as_ref().and_then(Option::as_ref);
    if let Some(age) = wanted.and_then(|wanted| wanted.max_parental_rating) {
        return FamilyCaption {
            key: if age <= 0 {
                "familyMobile:page.allAudiences"
            } else {
                "familyMobile:page.ageUpTo"
            },
            age: Some(age),
        };
    }
    let key = match profile.kind {
        FamilyProfileKind::Owner => "family:kindOwner",
        FamilyProfileKind::Member if profile.parent == Some(true) => "family:kindParent",
        FamilyProfileKind::Member => "family:kindMember",
        FamilyProfileKind::Guest => "family:kindGuest",
    };
    FamilyCaption { key, age: None }
}

pub(super) fn person_of(
    context: &CoreContext,
    raw: &Value,
    overview: &FamilyOverview,
    profile: &FamilyProfile,
) -> FamilyPagePerson {
    let listed = array(raw, "/family/profiles");
    let own_line = listed
        .iter()
        .find(|line| text(line, "userId") == Some(profile.user_id.as_str()));
    let line = own_line.unwrap_or(&Value::Null);
    let viewer = context.session.user_id();
    let actions = profile_actions(overview, profile, viewer.as_deref(), None);
    let capabilities: Vec<String> = context.capabilities.server().into_iter().map(str::to_owned).collect();
    let editing = family_simple_editing(overview, profile, viewer.as_deref(), &capabilities, None);
    FamilyPagePerson {
        user_id: profile.user_id.clone(),
        name: text(line, "name").unwrap_or_default().to_owned(),
        kind: match profile.kind {
            FamilyProfileKind::Owner => "owner",
            FamilyProfileKind::Member => "member",
            FamilyProfileKind::Guest => "guest",
        },
        caption: caption_of(profile),
        color_stops: profile_color_stops(profile.color.as_deref().unwrap_or_default()).map(str::to_owned),
        photo_url: photo_url(context, &profile.user_id, profile.image_tag.as_deref()),
        has_pin: profile.has_pin == Some(true),
        own: is_own_profile(profile, viewer.as_deref()),
        created_by_name: text(line, "createdByName").map(str::to_owned),
        since_ms: moment(line, "since"),
        opens: editing.any || actions.pin || actions.remove || actions.right.is_some() || profile.parental.is_some(),
    }
}

fn received(context: &CoreContext, line: &Value) -> Option<FamilyInvitationReceived> {
    let owner_user_id = text(line, "ownerUserId").unwrap_or_default().to_owned();
    Some(FamilyInvitationReceived {
        id: text(line, "id")?.to_owned(),
        owner_name: text(line, "ownerName").unwrap_or_default().to_owned(),
        owner_photo_url: photo_url(context, &owner_user_id, text(line, "ownerImageTag")),
        owner_user_id,
        expires_ms: moment(line, "expiresAt"),
    })
}

fn sent(line: &Value) -> Option<FamilyInvitationSent> {
    Some(FamilyInvitationSent {
        id: text(line, "id")?.to_owned(),
        name: text(line, "inviteeName").unwrap_or_default().to_owned(),
        sent_ms: moment(line, "createdAt"),
        expires_ms: moment(line, "expiresAt"),
    })
}

/// Ce que la page dit d'elle-même, dans l'ordre : ce que l'administration a coupé, ce que son rôle
/// permet, l'obstacle d'un geste qu'elle montre.
fn notes_of(overview: &FamilyOverview, invite: &FamilyGrowthOffer, guest: &FamilyGrowthOffer) -> Vec<String> {
    let (account, switches) = (&overview.account, &overview.switches);
    let role = overview.family.as_ref().map(|family| family.role);
    let actions = family_actions(overview);
    let mut notes: Vec<String> = Vec::new();
    let mut say = |key: &str| {
        if !notes.iter().any(|note| note == key) {
            notes.push(key.to_owned());
        }
    };
    if !account.personal_session {
        say("familyWeb:notice.personalOnly");
        return notes;
    }
    if !switches.families {
        say("familyWeb:notice.disabled");
    } else if !switches.guests {
        say("familyWeb:notice.guestsDisabled");
    }
    if role == Some(FamilyRole::Member) {
        say("familyWeb:shared.memberNotice");
        // Un membre sans le droit du propriétaire apprend pourquoi : c'est une règle de SA famille.
        if actions.add_guest == Some("family.guest_right_required") {
            say("family:errors.guest_right_required");
        } else if guest.shown {
            say("familyMobile:memberMayCreate");
        }
    }
    for blocked in [invite, guest].into_iter().filter(|offer| offer.shown) {
        if let Some(key) = &blocked.blocked {
            say(key);
        }
    }
    notes
}

/// La page d'après la réponse du serveur. Règle PURE, les adresses des photos à part.
pub(super) fn page_of(context: &CoreContext, raw: &Value, overview: &FamilyOverview, now: i64) -> FamilyPage {
    let family = overview.family.as_ref();
    let role = family.map(|family| family.role);
    let personal = overview.account.personal_session;
    let growth = family_growth(overview);
    let actions = family_actions(overview);
    let offer = |shown: bool, refusal: Option<&'static str>| FamilyGrowthOffer {
        shown: personal && shown,
        blocked: refusal.map(family_error_key),
    };
    let invite = offer(growth.invite, actions.invite);
    let add_guest = offer(growth.add_guest, actions.add_guest);
    let counts = family_counts(overview);
    let limits = server_family_limits(overview);
    let whole = |count: usize| i64::try_from(count).unwrap_or(i64::MAX);
    let can_join = raw.pointer("/account/canJoin").and_then(Value::as_bool) == Some(true);
    let has_pin = raw.pointer("/account/hasPin").and_then(Value::as_bool) == Some(true);
    let answers = !answerable_invitations(overview).is_empty() && family.is_none() && personal;
    FamilyPage {
        direct: false,
        empty: !family_entry_shown(Some(overview), now),
        joined: family.is_some(),
        family_id: raw.pointer("/family/id").and_then(Value::as_str).map(str::to_owned),
        owner_name: family
            .filter(|_| role == Some(FamilyRole::Member))
            .map(|family| family.owner.name.clone()),
        places: FamilyPlaces {
            profiles: whole(counts.profiles),
            guests: whole(counts.guests),
            max_profiles: limits.max_profiles,
            max_guests: limits.max_guests,
        },
        people: family
            .map(|family| {
                let person = |profile| person_of(context, raw, overview, profile);
                family.profiles.iter().map(person).collect()
            })
            .unwrap_or_default(),
        received: if answers {
            array(raw, "/incoming")
                .iter()
                .filter_map(|line| received(context, line))
                .collect()
        } else {
            Vec::new()
        },
        sent: if role == Some(FamilyRole::Owner) {
            array(raw, "/family/pendingInvitations")
                .iter()
                .filter_map(sent)
                .collect()
        } else {
            Vec::new()
        },
        own_pin: (personal && (can_join || family.is_some())).then_some(FamilyOwnPin {
            has_pin,
            // Conseillé à qui a une famille ; jamais au compte de démonstration, qui n'en pose pas.
            advised: family.is_some() && !has_pin && !overview.account.review_account,
        }),
        can_leave: personal && role == Some(FamilyRole::Member),
        can_dissolve: personal && role == Some(FamilyRole::Owner),
        notes: notes_of(overview, &invite, &add_guest),
        invite,
        add_guest,
        ..FamilyPage::default()
    }
}

pub(super) async fn page(context: &CoreContext) -> Result<Option<FamilyPage>, Refusal> {
    let found = overview_of(context).await?;
    Ok(found.map(|(raw, overview)| page_of(context, &raw, &overview, context.now_ms())))
}

/// L'invitation dont l'affiche se montre : celle demandée, sinon la plus ancienne ni écartée, ni
/// expirée, ni remise à plus tard.
pub(super) async fn poster(
    context: &CoreContext,
    dismissed: &[String],
    requested: Option<&str>,
) -> Result<Option<FamilyInvitationReceived>, Refusal> {
    let Some((raw, overview)) = overview_of(context).await? else {
        return Ok(None);
    };
    let picked = pick_poster_invitation(
        answerable_invitations(&overview),
        context.now_ms(),
        dismissed,
        requested,
    );
    let Some(id) = picked.map(|invitation| invitation.id.clone()) else {
        return Ok(None);
    };
    let line = array(&raw, "/incoming")
        .iter()
        .find(|line| text(line, "id") == Some(id.as_str()));
    Ok(line.and_then(|line| received(context, line)))
}
