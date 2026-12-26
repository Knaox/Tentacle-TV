//! CE QUE « QUI REGARDE ? » MONTRE, dans les deux modes : les profils de la Famille avec un serveur,
//! les comptes de l'appareil en direct. Une seule forme, prête à dessiner — profil en cours, cadenas,
//! légende, « Gérer », « Annuler » : plus rien ne se recalcule dans un écran.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::super::contract::FamilyProfileKind;
use super::super::iso_date::js_date_parse;
use super::super::picker_door::{PickerLaunchSetting, PickerProfilesView, PickerTile};
use super::super::rules::same_user_id;
use crate::accounts::direct::{AccountRef, DirectAccountsState, DirectLaunch, DirectProfile};

/// Une phrase courte : sa clé, et l'heure (ms) qu'elle cite — écrite à l'heure de l'appareil.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WhoCaption {
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub key: crate::wire::FixedStr,
    #[ts(type = "number | null")]
    pub until_ms: Option<i64>,
}

impl WhoCaption {
    pub(super) fn of(key: &'static str) -> Self {
        Self { key, until_ms: None }
    }
}

/// Un profil, prêt à dessiner.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WhoTile {
    /// Avec un serveur : le compte du profil. En direct : la clé du compte sur l'appareil.
    pub id: String,
    /// Le compte Jellyfin derrière ce profil, dans les deux modes.
    pub user_id: String,
    pub name: String,
    /// `owner`, `member`, `guest` ; `account` : un compte de l'appareil hors de toute famille.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub kind: crate::wire::FixedStr,
    /// Les deux arrêts du dégradé de sa couleur.
    pub color_stops: [String; 2],
    pub photo_url: Option<String>,
    /// La même en grand : un portrait plein écran (Jellyfin n'agrandit jamais).
    pub portrait_url: Option<String>,
    /// Le choisir demande un code.
    pub needs_pin: bool,
    /// Un code protège ce profil, même en cours.
    pub has_pin: bool,
    pub current: bool,
    /// Trop d'essais : bloqué, jusqu'à (ISO, et la même en ms).
    pub locked: bool,
    pub locked_until: Option<String>,
    #[ts(type = "number | null")]
    pub locked_until_ms: Option<i64>,
    /// Déconnecté de cet appareil (ou jamais connu ici) : le choisir mène à sa connexion.
    pub signed_out: bool,
    /// Sa légende du moment, et celle qu'il a quand il n'est pas « en cours ».
    pub caption: Option<WhoCaption>,
    pub rest_caption: Option<WhoCaption>,
    /// En direct : le compte de l'appareil que la tuile ouvre.
    pub account: Option<AccountRef>,
}

impl WhoTile {
    fn written(mut self) -> Self {
        self.caption = if self.locked {
            Some(WhoCaption {
                key: "profilePicker:lockedUntil",
                until_ms: self.locked_until_ms,
            })
        } else if self.current {
            Some(WhoCaption::of("profilePicker:current"))
        } else {
            self.rest_caption.clone()
        };
        self
    }
}

/// L'écran entier.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WhoBoard {
    pub tiles: Vec<WhoTile>,
    /// La case « Ne plus proposer » à l'arrivée ; `null` : pas de case.
    pub stay: Option<bool>,
    /// Le profil d'où la famille se gère : le sien.
    pub manager: Option<String>,
    /// On vient d'un profil ouvert : « Annuler » y retourne.
    pub can_cancel: bool,
    /// Les comptes de l'appareil (sans serveur Tentacle).
    pub direct: bool,
}

/// La largeur d'un portrait plein écran.
const PORTRAIT_WIDTH: u32 = 1280;

/// L'adresse d'une photo, redemandée en grand. Règle PURE.
fn portrait_of(url: &str) -> String {
    const PARAMETER: &str = "maxWidth=";
    let Some(at) = url.find(PARAMETER).map(|at| at + PARAMETER.len()) else {
        return url.to_owned();
    };
    let digits = url[at..].bytes().take_while(u8::is_ascii_digit).count();
    format!("{}{PORTRAIT_WIDTH}{}", &url[..at], &url[at + digits..])
}

fn kind_of(kind: &str) -> &'static str {
    match kind {
        "owner" => "owner",
        "guest" => "guest",
        _ => "member",
    }
}

fn server_tile(tile: &PickerTile) -> WhoTile {
    let kind = kind_of(&tile.kind);
    WhoTile {
        id: tile.user_id.clone(),
        user_id: tile.user_id.clone(),
        name: tile.name.clone(),
        kind,
        color_stops: tile.color_stops.clone(),
        photo_url: tile.photo_url.clone(),
        portrait_url: tile.photo_url.as_deref().map(portrait_of),
        needs_pin: tile.has_pin && !tile.current,
        has_pin: tile.has_pin,
        current: tile.current,
        locked: tile.locked,
        locked_until: tile.locked_until.clone(),
        locked_until_ms: tile.locked_until_ms,
        signed_out: false,
        caption: None,
        rest_caption: (kind == "guest").then(|| WhoCaption::of("family:kindGuest")),
        account: None,
    }
}

fn direct_kind(kind: Option<FamilyProfileKind>) -> &'static str {
    match kind {
        Some(FamilyProfileKind::Owner) => "owner",
        Some(FamilyProfileKind::Member) => "member",
        Some(FamilyProfileKind::Guest) => "guest",
        None => "account",
    }
}

fn direct_tile(profile: &DirectProfile) -> WhoTile {
    let rest_caption = match (profile.signed_in, profile.family_kind) {
        // Un profil de la Famille que cet appareil n'a jamais connu.
        (false, Some(_)) if profile.last_used_at == 0 => Some("familyDirect:notOnDevice"),
        (false, _) => Some("profilePicker:direct.reconnect"),
        (true, Some(FamilyProfileKind::Guest)) => Some("familyDirect:kindGuest"),
        _ => None,
    };
    WhoTile {
        id: profile.key.clone(),
        user_id: profile.account.user_id.clone(),
        name: profile.name.clone(),
        kind: direct_kind(profile.family_kind),
        color_stops: profile.color_stops.map(str::to_owned),
        photo_url: profile.photo_url.clone(),
        portrait_url: profile.photo_url.as_deref().map(portrait_of),
        needs_pin: profile.signed_in && profile.has_pin && !profile.current,
        has_pin: profile.signed_in && profile.has_pin,
        current: profile.current,
        locked: profile.locked_until.is_some(),
        locked_until: profile.locked_until.clone(),
        locked_until_ms: profile.locked_until.as_deref().and_then(js_date_parse),
        signed_out: !profile.signed_in,
        caption: None,
        rest_caption: rest_caption.map(WhoCaption::of),
        account: Some(profile.account.clone()),
    }
}

/// La liste telle qu'un mode la dit, avant de savoir d'où on la regarde.
pub(super) struct Listing {
    pub tiles: Vec<WhoTile>,
    pub stay: Option<bool>,
    /// Avec un serveur : le profil du compte lui-même.
    pub personal: Option<String>,
    /// La question se pose à l'ouverture.
    pub asks: bool,
    /// Avec un serveur : « Changer de profil » et le réglage de l'appareil.
    pub setting: Option<PickerLaunchSetting>,
}

impl Listing {
    pub fn of_server(view: &PickerProfilesView) -> Self {
        Self {
            tiles: view.tiles.iter().map(server_tile).collect(),
            stay: view.stay_initial,
            personal: view.personal_profile_id.clone(),
            asks: view.shows_at_launch,
            setting: Some(view.launch_setting.clone()),
        }
    }

    pub fn of_device(state: &DirectAccountsState) -> Self {
        Self {
            tiles: state.picker.profiles.iter().map(direct_tile).collect(),
            // Dès deux comptes, comme avec un serveur.
            stay: state.picker.picker_required.then_some(state.picker.stay_checked),
            personal: None,
            asks: state.launch == DirectLaunch::Picker,
            setting: None,
        }
    }

    fn direct(&self) -> bool {
        self.setting.is_none()
    }

    /// Vue de la SESSION : avec un serveur, le profil en cours est celui de l'app, jamais celui que le
    /// serveur retient pour l'appareil (le dernier choisi ici, même si l'app est revenue au compte).
    pub fn seen_by(mut self, user: Option<&str>) -> Self {
        if self.direct() || self.personal.is_none() {
            return self;
        }
        for tile in &mut self.tiles {
            tile.current = user.is_some_and(|user| same_user_id(user, &tile.id));
            tile.needs_pin = tile.has_pin && !tile.current;
        }
        self
    }

    /// À L'OUVERTURE, personne n'est « en cours » : le cadenas de SON profil se montre comme les autres.
    fn at_launch(mut self) -> Self {
        for tile in &mut self.tiles {
            tile.current = false;
            tile.needs_pin = tile.has_pin;
        }
        self
    }

    pub fn current(&self) -> Option<&WhoTile> {
        self.tiles.iter().find(|tile| tile.current)
    }

    /// Une séance de PROFIL : le compte de la session n'est pas celui de l'appareil. Inconnu en direct.
    pub fn profile_session(&self, user: Option<&str>) -> bool {
        self.personal
            .as_deref()
            .is_some_and(|personal| !user.is_some_and(|user| same_user_id(user, personal)))
    }

    /// « Gérer les profils » : à l'ouverture, SON profil (derrière son code) ; depuis une session, la
    /// sienne seulement — jamais depuis le profil d'un autre.
    pub(super) fn manager(&self, opening: bool) -> Option<String> {
        if self.direct() {
            return self.current().map(|tile| tile.id.clone());
        }
        let personal = self.personal.clone()?;
        let own = self.current().is_some_and(|tile| same_user_id(&tile.id, &personal));
        (opening || own).then_some(personal)
    }

    pub fn board(self, opening: bool) -> WhoBoard {
        let listing = if opening { self.at_launch() } else { self };
        WhoBoard {
            stay: listing.stay,
            manager: listing.manager(opening),
            can_cancel: listing.current().is_some(),
            direct: listing.direct(),
            tiles: listing.tiles.into_iter().map(WhoTile::written).collect(),
        }
    }
}
