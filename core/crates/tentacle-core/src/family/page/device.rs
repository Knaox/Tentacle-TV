//! La page « Famille » SANS serveur : la famille gardée chez Jellyfin (`direct::view`), dans la même
//! forme. Ce qui n'existe pas ici n'y est pas : ni invitation à distance, ni âge, ni bibliothèques.

use super::super::contract::FamilyProfileKind;
use super::super::direct::sheet::SheetGesture;
use super::super::direct::{FamilySource, FamilyTile, FamilyView, GuestsBlock};
use super::super::gestures::FamilyRight;
use super::person::{FamilyPersonRight, FamilyPersonSheet};
use super::{FamilyCaption, FamilyGrowthOffer, FamilyOwnPin, FamilyPage, FamilyPagePerson, FamilyPlaces, photo_url};
use crate::context::CoreContext;

fn kind_of(kind: FamilyProfileKind) -> &'static str {
    match kind {
        FamilyProfileKind::Owner => "owner",
        FamilyProfileKind::Member => "member",
        FamilyProfileKind::Guest => "guest",
    }
}

fn caption_of(tile: &FamilyTile) -> FamilyCaption {
    let key = match tile.kind {
        _ if !tile.on_device => "familyDirect:notOnDevice",
        FamilyProfileKind::Owner => "family:kindOwner",
        FamilyProfileKind::Member if tile.parent => "family:kindParent",
        FamilyProfileKind::Member => "family:kindMember",
        FamilyProfileKind::Guest => "family:kindGuest",
    };
    FamilyCaption { key, age: None }
}

fn person_of(context: &CoreContext, view: &FamilyView, tile: &FamilyTile) -> FamilyPagePerson {
    let creator = tile.created_by.as_deref();
    let created_by = |other: &&FamilyTile| creator == Some(other.user_id.as_str());
    FamilyPagePerson {
        user_id: tile.user_id.clone(),
        name: tile.name.clone(),
        kind: kind_of(tile.kind),
        caption: caption_of(tile),
        color_stops: super::super::client::profile_color_stops(tile.color).map(str::to_owned),
        photo_url: photo_url(context, &tile.user_id, tile.image_tag.as_deref()),
        has_pin: tile.has_pin,
        own: tile.current,
        created_by_name: view.profiles.iter().find(created_by).map(|other| other.name.clone()),
        since_ms: None,
        opens: !tile.gestures.is_empty(),
    }
}

/// Un geste qui a un sens pour ce compte se montre avec son obstacle ; celui que Jellyfin réserve à ses
/// administrateurs aussi : l'écran dit pourquoi, il ne le cache pas.
fn guests_offer(view: &FamilyView) -> FamilyGrowthOffer {
    // Un invité regarde, il ne gère rien : pas même un geste fermé.
    let blocked = view.guests_block.map(|block| {
        match block {
            GuestsBlock::NotAdministrator => "familyDirect:guestsNotAdministrator",
            GuestsBlock::NoRight => "familyDirect:guestsNoRight",
            GuestsBlock::FamilyFull => "familyDirect:familyFull",
            GuestsBlock::GuestsFull => "familyDirect:guestsFull",
            GuestsBlock::ReadOnly => "familyDirect:readOnly",
        }
        .to_owned()
    });
    FamilyGrowthOffer {
        shown: matches!(view.role, Some(FamilyProfileKind::Owner | FamilyProfileKind::Member)),
        blocked,
    }
}

pub(super) fn page(context: &CoreContext, view: &FamilyView, own_pin: Option<bool>) -> FamilyPage {
    let joined = view.role.is_some();
    let guests = view
        .profiles
        .iter()
        .filter(|tile| tile.kind == FamilyProfileKind::Guest);
    let mut notes: Vec<String> = vec!["familyDirect:intro".to_owned()];
    match view.source {
        Some(FamilySource::Cache) => notes.push("familyDirect:sourceCache".to_owned()),
        Some(FamilySource::Snapshot) => notes.push("familyDirect:sourceSnapshot".to_owned()),
        _ => {}
    }
    if joined && !view.writable {
        notes.push("familyDirect:readOnly".to_owned());
    }
    FamilyPage {
        direct: true,
        empty: false,
        joined,
        family_id: None,
        owner_name: view
            .owner_name
            .clone()
            .filter(|_| view.role != Some(FamilyProfileKind::Owner)),
        places: FamilyPlaces {
            profiles: i64::try_from(view.profiles.len()).unwrap_or(i64::MAX),
            guests: i64::try_from(guests.count()).unwrap_or(i64::MAX),
            max_profiles: view.max_profiles,
            max_guests: view.max_guests,
        },
        people: view
            .profiles
            .iter()
            .map(|tile| person_of(context, view, tile))
            .collect(),
        add_guest: guests_offer(view),
        add_member: view.can_add_member,
        can_found: view.can_found,
        joinable: view.joinable.clone(),
        // Le code d'un invité est à qui l'a créé, comme avec un serveur.
        own_pin: own_pin
            .filter(|_| view.role != Some(FamilyProfileKind::Guest))
            .map(|has_pin| FamilyOwnPin {
                has_pin,
                advised: joined && !has_pin,
            }),
        can_leave: view.role == Some(FamilyProfileKind::Member),
        can_dissolve: view.role == Some(FamilyProfileKind::Owner) && view.writable,
        notes,
        ..FamilyPage::default()
    }
}

/// La fiche d'une personne : les gestes que `direct::sheet` lui donne, dans la forme commune.
pub(super) fn person(context: &CoreContext, view: &FamilyView, user_id: &str) -> Option<FamilyPersonSheet> {
    let tile = view.profiles.iter().find(|tile| tile.user_id == user_id)?;
    let mut sheet = FamilyPersonSheet::of(person_of(context, view, tile));
    for gesture in &tile.gestures {
        match gesture {
            SheetGesture::Pin { has_pin } => sheet.pin = Some(*has_pin),
            SheetGesture::ParentRole { on, blocked } => sheet.rights.push(FamilyPersonRight {
                right: FamilyRight::Parent,
                on: *on,
                blocked: *blocked,
                label_key: "familyDirect:parent",
                hint_key: "familyDirect:parentCaption",
            }),
            SheetGesture::CreateGuests { on } => sheet.rights.push(FamilyPersonRight {
                right: FamilyRight::CreateGuests,
                on: *on,
                blocked: false,
                label_key: "familyDirect:allowGuests",
                hint_key: "family:rights.createGuestsHint",
            }),
            SheetGesture::Delete | SheetGesture::Remove => sheet.can_remove = true,
        }
    }
    Some(sheet)
}
