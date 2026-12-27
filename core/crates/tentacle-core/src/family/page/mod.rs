//! LA PAGE « FAMILLE » — une seule vue pour les deux modes : qui en fait partie, ce qu'on peut y faire
//! d'ici, les invitations, son code. L'écran dessine ; il ne sait ni les rôles, ni les limites, ni ce que
//! le serveur a coupé. `person` : la fiche d'un profil.
//!
//! - `server` : d'après `GET /api/family` et les règles clientes (`client`) ;
//! - `device` : la famille gardée chez Jellyfin (`direct`).

mod device;
mod person;
mod server;
#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::client::profile_color_stops;
use super::contract::FAMILY_PROFILE_COLORS;
use super::direct::JoinOffer;
use super::picker_tiles::tile_photo_request;
use crate::accounts::direct::DirectAccountsIntent;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::session::SessionMode;

pub use person::{FamilyAgeRow, FamilyAges, FamilyPersonRight, FamilyPersonSheet};

/// Un mot court sous un nom : sa clé, et l'âge qu'elle cite s'il y en a un.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FamilyCaption {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub key: crate::wire::FixedStr,
    #[ts(type = "number | null")]
    pub age: Option<i64>,
}

/// Une personne de la famille.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FamilyPagePerson {
    pub user_id: String,
    pub name: String,
    /// `owner`, `member`, `guest`.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub kind: crate::wire::FixedStr,
    pub caption: FamilyCaption,
    pub color_stops: [String; 2],
    pub photo_url: Option<String>,
    pub has_pin: bool,
    /// Le compte ouvert lui-même.
    pub own: bool,
    /// Qui a créé cet invité.
    pub created_by_name: Option<String>,
    #[ts(type = "number | null")]
    pub since_ms: Option<i64>,
    /// Sa fiche a quelque chose à dire ou à régler.
    pub opens: bool,
}

/// Un geste qui fait grandir la famille : offert, et l'obstacle à dire s'il ne peut pas aboutir.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FamilyGrowthOffer {
    pub shown: bool,
    /// La clé de ce qui l'empêche maintenant (famille complète…).
    pub blocked: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FamilyInvitationReceived {
    pub id: String,
    pub owner_name: String,
    pub owner_user_id: String,
    pub owner_photo_url: Option<String>,
    #[ts(type = "number | null")]
    pub expires_ms: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FamilyInvitationSent {
    pub id: String,
    pub name: String,
    #[ts(type = "number | null")]
    pub sent_ms: Option<i64>,
    #[ts(type = "number | null")]
    pub expires_ms: Option<i64>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FamilyPlaces {
    #[ts(type = "number")]
    pub profiles: i64,
    #[ts(type = "number")]
    pub guests: i64,
    #[ts(type = "number")]
    pub max_profiles: i64,
    #[ts(type = "number")]
    pub max_guests: i64,
}

/// Son propre code.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FamilyOwnPin {
    pub has_pin: bool,
    /// « Posez votre code » : conseillé tant qu'il manque.
    pub advised: bool,
}

/// Une couleur qu'un invité peut porter : ce qui se renvoie, et ses deux teintes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct FamilyGuestColor {
    pub color: String,
    pub stops: [String; 2],
}

fn guest_colors() -> Vec<FamilyGuestColor> {
    FAMILY_PROFILE_COLORS
        .iter()
        .map(|color| FamilyGuestColor {
            color: (*color).to_owned(),
            stops: profile_color_stops(color).map(str::to_owned),
        })
        .collect()
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct FamilyPage {
    /// Gardée chez Jellyfin, sans serveur Tentacle : le code y est un rideau, l'écran le dit.
    pub direct: bool,
    /// Rien à faire ici (ni famille, ni invitation, ni geste) : la page n'existe pas.
    pub empty: bool,
    /// Le compte ouvert a une famille.
    pub joined: bool,
    pub family_id: Option<String>,
    /// Le propriétaire, quand ce n'est pas le compte ouvert.
    pub owner_name: Option<String>,
    pub places: FamilyPlaces,
    pub people: Vec<FamilyPagePerson>,
    pub received: Vec<FamilyInvitationReceived>,
    pub sent: Vec<FamilyInvitationSent>,
    pub invite: FamilyGrowthOffer,
    pub add_guest: FamilyGrowthOffer,
    /// Les couleurs offertes à un nouvel invité.
    pub guest_colors: Vec<FamilyGuestColor>,
    /// En direct : ajouter un membre, c'est le connecter sur cet appareil.
    pub add_member: bool,
    /// En direct : fonder la sienne, ou rejoindre celle d'un propriétaire connecté ici.
    pub can_found: bool,
    pub joinable: Vec<JoinOffer>,
    /// `null` : il ne se règle pas d'ici.
    pub own_pin: Option<FamilyOwnPin>,
    pub can_leave: bool,
    pub can_dissolve: bool,
    /// Ce qu'il faut savoir : des clés, qui peuvent citer `{{owner}}`.
    pub notes: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export)]
pub enum FamilyPageIntent {
    /// La page. Rien : ce serveur n'a pas de Famille.
    FamilyPage,
    /// La fiche d'un profil ; rien : il n'est plus dans la famille.
    FamilyPerson { user_id: String },
    /// Changer l'âge maximal d'un profil ; `key` : celle d'une ligne de sa fiche.
    FamilySetAge { user_id: String, key: String },
    /// L'invitation à montrer d'elle-même, ou celle demandée ; `dismissed` : écartées pendant ce lancement.
    FamilyPoster {
        #[serde(default)]
        dismissed: Vec<String>,
        #[serde(default)]
        requested_id: Option<String>,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "type", content = "data", rename_all = "camelCase")]
#[ts(export)]
pub enum FamilyPageAnswer {
    FamilyPage(Option<Box<FamilyPage>>),
    FamilyPerson(Option<Box<FamilyPersonSheet>>),
    FamilySetAge(()),
    FamilyPoster(Option<Box<FamilyInvitationReceived>>),
}

/// L'adresse d'une photo chez le Jellyfin de la session ; rien sans étiquette.
pub(super) fn photo_url(context: &CoreContext, user_id: &str, image_tag: Option<&str>) -> Option<String> {
    let (path, query) = tile_photo_request(user_id, image_tag)?;
    Some(context.jellyfin().ok()?.url(&path, &query))
}

fn on_device(context: &CoreContext) -> bool {
    context.session.mode() == Some(SessionMode::Direct)
}

fn dressed(page: FamilyPage) -> Box<FamilyPage> {
    let guest_colors = if page.add_guest.shown {
        guest_colors()
    } else {
        Vec::new()
    };
    Box::new(FamilyPage { guest_colors, ..page })
}

pub async fn handle_page(context: &CoreContext, intent: FamilyPageIntent) -> Result<FamilyPageAnswer, Refusal> {
    use FamilyPageAnswer as A;
    let direct = on_device(context);
    Ok(match intent {
        FamilyPageIntent::FamilyPage if direct => {
            let (view, own_pin) = read_device(context).await?;
            A::FamilyPage(Some(dressed(device::page(context, &view, own_pin))))
        }
        FamilyPageIntent::FamilyPage => A::FamilyPage(server::page(context).await?.map(dressed)),
        FamilyPageIntent::FamilyPerson { user_id } if direct => {
            let (view, _) = read_device(context).await?;
            A::FamilyPerson(device::person(context, &view, &user_id).map(Box::new))
        }
        FamilyPageIntent::FamilyPerson { user_id } => {
            A::FamilyPerson(person::sheet(context, &user_id).await?.map(Box::new))
        }
        FamilyPageIntent::FamilySetAge { user_id, key } => {
            person::set_age(context, &user_id, &key).await?;
            A::FamilySetAge(())
        }
        // Sans serveur, personne n'invite à distance.
        FamilyPageIntent::FamilyPoster { .. } if direct => A::FamilyPoster(None),
        FamilyPageIntent::FamilyPoster {
            dismissed,
            requested_id,
        } => A::FamilyPoster(
            server::poster(context, &dismissed, requested_id.as_deref())
                .await?
                .map(Box::new),
        ),
    })
}

/// La famille gardée chez Jellyfin, et le code du compte ouvert (absent : cet appareil n'en garde pas).
async fn read_device(context: &CoreContext) -> Result<(super::direct::FamilyView, Option<bool>), Refusal> {
    let view = super::direct::handle_direct_family(context, super::direct::DirectFamilyIntent::DirectFamily).await?;
    let state = crate::accounts::ask_direct(context, DirectAccountsIntent::DirectState).await?;
    let own = state.picker.profiles.iter().find(|profile| profile.current);
    Ok((view, own.filter(|_| state.local_pin_available).map(|own| own.has_pin)))
}
