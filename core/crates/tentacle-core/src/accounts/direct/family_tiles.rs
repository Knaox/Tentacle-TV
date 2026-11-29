//! « Qui regarde ? » avec la FAMILLE sans serveur (`family::direct`) : les
//! comptes de l'appareil ET les personnes de leur famille, dans l'ordre de la
//! famille (propriétaire, membres, invités), puis les autres comptes.
//!
//! - une personne dont l'appareil a le jeton s'ouvre comme tout compte ;
//! - un propriétaire ou un membre absent de l'appareil : « à connecter » — le
//!   choisir mène à la connexion (son serveur et son nom remplis) ;
//! - un invité absent : il s'ouvre si un administrateur de Jellyfin est
//!   connecté sur l'appareil (son jeton s'y fabrique, `family::direct::mint_guest`).
//!
//! La famille se lit dans la dernière composition gardée par l'appareil
//! (`tentacle_direct_family`) : « Qui regarde ? » s'ouvre hors ligne.

use super::door::DirectSignInPrompt;
use super::model::{AccountRef, DeviceAccounts, account_key};
use super::picker::DirectProfile;
use crate::family::client::profile_color_stops;
use crate::family::contract::FamilyProfileKind;
use crate::family::direct::{FamilyCache, FamilyDocument};
use crate::family::rules::same_user_id;

/// Les familles qui concernent cet appareil : celles où figure un de ses comptes connectés.
pub fn device_families<'a>(accounts: &DeviceAccounts, cache: &'a FamilyCache) -> Vec<&'a FamilyDocument> {
    cache
        .families
        .values()
        .filter(|family| {
            accounts.accounts.iter().any(|account| {
                account.signed_in
                    && same_user_id(&account.server_id, &family.server_id)
                    && family.kind_of(&account.user_id).is_some()
            })
        })
        .collect()
}

/// La place d'un compte de l'appareil dans une de ces familles.
pub fn family_kind_of(families: &[&FamilyDocument], server_id: &str, user_id: &str) -> Option<FamilyProfileKind> {
    families
        .iter()
        .filter(|family| same_user_id(&family.server_id, server_id))
        .find_map(|family| family.kind_of(user_id))
}

/// La couleur d'un compte de l'appareil dans une de ces familles (celle choisie pour un invité).
pub fn family_color_of(families: &[&FamilyDocument], server_id: &str, user_id: &str) -> Option<&'static str> {
    families
        .iter()
        .filter(|family| same_user_id(&family.server_id, server_id))
        .find_map(|family| {
            family
                .people()
                .into_iter()
                .find(|(_, person)| same_user_id(&person.user_id, user_id))
                .map(|(_, person)| person.shown_color())
        })
}

/// L'adresse d'un serveur, d'après les comptes de l'appareil qui y vivent.
fn server_url(accounts: &DeviceAccounts, server_id: &str) -> Option<String> {
    accounts
        .accounts
        .iter()
        .find(|account| same_user_id(&account.server_id, server_id))
        .map(|account| account.server_url.clone())
}

/// Les tuiles des personnes de la famille que l'appareil ne retient pas encore.
pub fn absent_tiles(accounts: &DeviceAccounts, families: &[&FamilyDocument]) -> Vec<DirectProfile> {
    let mut tiles = Vec::new();
    for family in families {
        let Some(url) = server_url(accounts, &family.server_id) else {
            continue;
        };
        for (kind, person) in family.people() {
            let reference = AccountRef {
                server_id: family.server_id.clone(),
                user_id: person.user_id.clone(),
            };
            if accounts.find(&reference).is_some()
                || tiles.iter().any(|tile: &DirectProfile| tile.key == reference.key())
            {
                continue;
            }
            tiles.push(DirectProfile {
                key: account_key(&family.server_id, &person.user_id),
                account: reference,
                server_url: url.clone(),
                name: person.name.clone(),
                color: person.shown_color(),
                color_stops: profile_color_stops(person.shown_color()),
                has_pin: false,
                image_tag: person.image_tag.clone(),
                photo_url: super::picker::profile_photo_url(&url, &person.user_id, person.image_tag.as_deref()),
                locked_until: None,
                current: false,
                signed_in: false,
                last_used_at: 0,
                family_kind: Some(kind),
            });
        }
    }
    tiles
}

/// Le rang d'une tuile : l'ordre de la famille d'abord, puis l'arrivée sur l'appareil.
pub fn family_rank(families: &[&FamilyDocument], tile: &DirectProfile) -> usize {
    families
        .iter()
        .filter(|family| same_user_id(&family.server_id, &tile.account.server_id))
        .find_map(|family| {
            family
                .people()
                .iter()
                .position(|(_, person)| same_user_id(&person.user_id, &tile.account.user_id))
        })
        .unwrap_or(usize::MAX)
}

/// Ce que donne le choix d'une personne de la famille ABSENTE de l'appareil.
pub enum AbsentOpening {
    /// Un invité : son jeton peut se fabriquer ici.
    Guest(FamilyDocument),
    /// Un propriétaire ou un membre : il se connecte lui-même.
    SignIn(DirectSignInPrompt),
}

/// Une personne de la famille que l'appareil ne retient pas : que faire de son choix ?
pub fn absent_opening(accounts: &DeviceAccounts, cache: &FamilyCache, account: &AccountRef) -> Option<AbsentOpening> {
    let families = device_families(accounts, cache);
    let family = families.iter().find(|family| {
        same_user_id(&family.server_id, &account.server_id) && family.kind_of(&account.user_id).is_some()
    })?;
    let url = server_url(accounts, &family.server_id)?;
    match family.kind_of(&account.user_id)? {
        FamilyProfileKind::Guest => Some(AbsentOpening::Guest((*family).clone())),
        _ => {
            let person = family
                .people()
                .into_iter()
                .find(|(_, p)| same_user_id(&p.user_id, &account.user_id))?
                .1;
            Some(AbsentOpening::SignIn(DirectSignInPrompt {
                account: account.clone(),
                server_url: url,
                name: person.name.clone(),
            }))
        }
    }
}
