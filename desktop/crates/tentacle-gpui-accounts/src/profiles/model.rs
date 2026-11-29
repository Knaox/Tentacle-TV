//! Ce que « Qui regarde ? » montre, dans les DEUX modes : les tuiles (profils de la Famille avec
//! un serveur, comptes de l'appareil en direct), la case « Ne plus proposer », « Gérer les
//! profils ». Rien n'est décidé ici : ce sont les réponses du moteur, mises en forme.
use gpui::{Rgba, SharedString};
use tentacle_client::{
    AccountRef, DirectAccountsState, DirectLaunch, DirectProfile, FamilyProfileKind, PickerLaunchSetting,
    PickerProfilesView, PickerTile,
};
use tentacle_gpui_kit::{t, theme};

use super::clock::clock_time;

/// Une tuile, prête à dessiner.
#[derive(Clone, Debug, PartialEq)]
pub struct Tile {
    pub id: String,
    pub name: String,
    /// Les deux arrêts du dégradé de sa couleur (135°).
    pub stops: [Rgba; 2],
    pub photo: Option<String>,
    /// Le choisir demande un code (le cadenas de la tuile).
    pub needs_pin: bool,
    /// Un code protège ce profil (même en cours).
    pub has_pin: bool,
    /// Sa légende quand il n'est pas « en cours » (« Invité »).
    pub rest_caption: Option<SharedString>,
    pub current: bool,
    /// Bloqué (trop d'essais) : grisé, sa légende en rouge.
    pub locked: bool,
    pub caption: Option<SharedString>,
    /// En direct : le compte de l'appareil que la tuile ouvre.
    pub account: Option<AccountRef>,
    /// Un INVITÉ de la Famille (sa séance n'a pas l'aide).
    pub guest: bool,
    /// En direct : déconnecté de CET appareil (ou jamais connecté ici) — grisé ; le choisir mène à
    /// sa connexion, jamais à sa session (F-20).
    pub signed_out: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Listing {
    pub tiles: Vec<Tile>,
    /// La case « Ne plus proposer à la prochaine ouverture » ; `None` : pas de case.
    pub stay: Option<bool>,
    /// Le profil qui gère la Famille depuis cet écran (`manageTarget`) : SON profil.
    pub manager: Option<String>,
    /// On vient d'un profil ouvert : « Annuler » y retourne.
    pub can_cancel: bool,
    /// À l'ouverture de l'app : la question se pose (le moteur le dit).
    pub wanted_at_launch: bool,
    /// Avec un serveur : « Changer de profil » et l'interrupteur de Réglages (`offer.rs`).
    pub setting: Option<PickerLaunchSetting>,
    /// Avec un serveur : le profil du compte lui-même.
    pub personal: Option<String>,
}

/// `#rrggbb` → couleur ; une valeur illisible : la teinte franche du thème.
pub fn stop_color(text: &str) -> Rgba {
    let digits = text.trim_start_matches('#');
    match (digits.len(), u32::from_str_radix(digits, 16)) {
        (6, Ok(value)) => theme::hex(value),
        _ => theme::palette().accent,
    }
}

fn server_tile(tile: &PickerTile) -> Tile {
    let rest_caption: Option<SharedString> = (tile.kind == "guest").then(|| t!("family:kindGuest").into());
    let caption = if tile.locked {
        Some(t!("profilePicker:lockedUntil", time = clock_time(tile.locked_until_ms)).into())
    } else if tile.current {
        Some(t!("profilePicker:current").into())
    } else {
        rest_caption.clone()
    };
    Tile {
        id: tile.user_id.clone(),
        name: tile.name.clone(),
        stops: [stop_color(&tile.color_stops[0]), stop_color(&tile.color_stops[1])],
        photo: tile.photo_url.clone(),
        needs_pin: tile.has_pin && !tile.current,
        has_pin: tile.has_pin,
        rest_caption,
        current: tile.current,
        locked: tile.locked,
        caption,
        account: None,
        guest: tile.kind == "guest",
        signed_out: false,
    }
}

impl Listing {
    /// Avec un serveur, le profil EN COURS est celui de la session de l'APP (`useActiveProfile`),
    /// jamais celui que le serveur retient pour l'appareil (`currentProfileId` : le dernier choisi
    /// ici, même si l'app est revenue au compte depuis). La session personnelle en découle.
    pub fn for_session(mut self, user: Option<&str>) -> Self {
        let Some(personal) = self.personal.clone().filter(|_| self.setting.is_some()) else {
            return self;
        };
        let same = |id: &str| user.is_some_and(|user| user.eq_ignore_ascii_case(id));
        for tile in &mut self.tiles {
            tile.current = same(&tile.id);
            tile.needs_pin = tile.has_pin && !tile.current;
            if !tile.locked {
                tile.caption = if tile.current {
                    Some(t!("profilePicker:current").into())
                } else {
                    tile.rest_caption.clone()
                };
            }
        }
        self.manager = same(&personal).then_some(personal);
        self.can_cancel = self.tiles.iter().any(|tile| tile.current);
        self
    }

    /// Une session de PROFIL (pas celle du compte) ; inconnu en direct.
    pub fn profile_session(&self, user: Option<&str>) -> bool {
        self.setting.is_some()
            && self
                .personal
                .as_deref()
                .is_some_and(|personal| !user.is_some_and(|user| user.eq_ignore_ascii_case(personal)))
    }

    /// À L'OUVERTURE de l'app, aucun profil n'est « en cours » (`switching` absent du web) : ni
    /// anneau, ni « Profil actuel », et le cadenas de SON profil se montre comme les autres.
    pub fn at_launch(mut self) -> Self {
        for tile in &mut self.tiles {
            if tile.current {
                tile.current = false;
                tile.needs_pin = tile.has_pin;
                if !tile.locked {
                    tile.caption = tile.rest_caption.clone();
                }
            }
        }
        self.can_cancel = false;
        // `manageTarget` sans profil actif : SON profil (le compte), jamais d'après ce que le serveur
        // retient pour l'appareil.
        if self.personal.is_some() {
            self.manager = self.personal.clone();
        } else if self.setting.is_none() {
            self.manager = None;
        }
        self
    }
}

/// Avec un serveur : les profils de la Famille (`family/pickerProfiles`).
pub fn server_listing(view: &PickerProfilesView) -> Listing {
    let personal_session = view.current_profile_id.is_none() || view.current_profile_id == view.personal_profile_id;
    Listing {
        tiles: view.tiles.iter().map(server_tile).collect(),
        stay: view.stay_initial,
        // Depuis la session d'un AUTRE profil, l'entrée n'existe que s'il gère : le moteur ne le
        // dit pas encore — elle reste alors absente.
        manager: view.personal_profile_id.clone().filter(|_| personal_session),
        can_cancel: view.tiles.iter().any(|tile| tile.current),
        wanted_at_launch: view.shows_at_launch,
        setting: Some(view.launch_setting.clone()),
        personal: view.personal_profile_id.clone(),
    }
}

fn direct_tile(profile: &DirectProfile) -> Tile {
    let rest_caption = match (profile.signed_in, profile.family_kind) {
        // Un profil de la Famille que cet appareil n'a jamais connu (`last_used_at` nul).
        (false, Some(_)) if profile.last_used_at == 0 => Some(t!("familyDirect:notOnDevice")),
        // Déconnecté de cet appareil : il s'y reconnecte (F-20).
        (false, _) => Some(t!("profilePicker:direct.reconnect")),
        (true, Some(FamilyProfileKind::Guest)) => Some(t!("familyDirect:kindGuest")),
        _ => None,
    }
    .map(SharedString::from);
    let caption = if profile.current {
        Some(t!("profilePicker:current").into())
    } else {
        rest_caption.clone()
    };
    Tile {
        id: profile.key.clone(),
        name: profile.name.clone(),
        stops: [stop_color(profile.color_stops[0]), stop_color(profile.color_stops[1])],
        photo: profile.photo_url.clone(),
        needs_pin: profile.signed_in && profile.has_pin && !profile.current,
        has_pin: profile.signed_in && profile.has_pin,
        rest_caption,
        current: profile.current,
        locked: profile.locked_until.is_some(),
        caption,
        account: Some(profile.account.clone()),
        guest: profile.family_kind == Some(FamilyProfileKind::Guest),
        signed_out: !profile.signed_in,
    }
}

/// En direct : les comptes que l'appareil retient (`accounts/directState`).
pub fn direct_listing(state: &DirectAccountsState) -> Listing {
    Listing {
        tiles: state.picker.profiles.iter().map(direct_tile).collect(),
        // « Ne plus proposer à l'ouverture » : dès deux comptes, comme avec un serveur.
        stay: state.picker.picker_required.then_some(state.picker.stay_checked),
        // « Gérer les profils » (D-26) : depuis le compte ouvert, Réglages › Famille — la famille
        // gardée chez Jellyfin, où l'on ajoute un membre. À l'ouverture (aucun compte ouvert) : rien.
        manager: state
            .picker
            .profiles
            .iter()
            .find(|profile| profile.current)
            .map(|profile| profile.key.clone()),
        can_cancel: state.picker.profiles.iter().any(|profile| profile.current),
        wanted_at_launch: state.launch == DirectLaunch::Picker,
        setting: None,
        personal: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tile(id: &str, current: bool) -> Tile {
        Tile {
            id: id.to_owned(),
            name: id.to_owned(),
            stops: [theme::hex(0), theme::hex(0)],
            photo: None,
            needs_pin: false,
            has_pin: true,
            rest_caption: None,
            current,
            locked: false,
            caption: None,
            account: None,
            guest: false,
            signed_out: false,
        }
    }

    /// F-20 : déconnecté de l'appareil, un compte reste montré — grisé, « Se reconnecter », sans
    /// cadenas (c'est son mot de passe qu'on lui redemande) ; un profil de la Famille jamais
    /// connecté ici garde sa légende.
    #[test]
    fn a_signed_out_account_is_greyed_and_asks_to_sign_in_again() {
        let profile = |signed_in: bool, last_used_at: i64, kind: Option<FamilyProfileKind>| DirectProfile {
            key: "srv:tom".to_owned(),
            account: AccountRef {
                server_id: "srv".to_owned(),
                user_id: "tom".to_owned(),
            },
            server_url: "http://jellyfin.test".to_owned(),
            name: "Tom".to_owned(),
            color: "violet",
            color_stops: ["#000000", "#ffffff"],
            has_pin: true,
            image_tag: None,
            photo_url: None,
            locked_until: None,
            current: false,
            signed_in,
            last_used_at,
            family_kind: kind,
        };
        let out = direct_tile(&profile(false, 5, Some(FamilyProfileKind::Member)));
        assert!(out.signed_out && !out.needs_pin && !out.has_pin);
        assert_eq!(
            out.caption.as_deref(),
            Some(t!("profilePicker:direct.reconnect").as_str())
        );
        let absent = direct_tile(&profile(false, 0, Some(FamilyProfileKind::Member)));
        assert_eq!(absent.caption.as_deref(), Some(t!("familyDirect:notOnDevice").as_str()));
        assert!(!direct_tile(&profile(true, 5, None)).signed_out);
    }

    #[test]
    fn the_current_profile_is_the_app_session_not_the_server_memory() {
        // Le serveur retient l'invité (choisi au lancement d'avant) ; l'app est revenue au compte.
        let listing = Listing {
            tiles: vec![tile("compte", false), tile("invite", true)],
            setting: Some(PickerLaunchSetting::default()),
            personal: Some("compte".to_owned()),
            ..Listing::default()
        }
        .for_session(Some("compte"));
        assert!(listing.tiles[0].current && !listing.tiles[1].current);
        assert!(listing.tiles[1].needs_pin, "le cadenas de l'autre profil revient");
        assert_eq!(listing.manager.as_deref(), Some("compte"));
        assert!(!listing.profile_session(Some("compte")));
        assert!(listing.profile_session(Some("invite")));
    }

    #[test]
    fn a_color_stop_reads_its_hex_and_falls_back_on_the_accent() {
        assert_eq!(stop_color("#a16207"), theme::hex(0xA16207));
        assert_eq!(stop_color("pas une couleur"), theme::palette().accent);
    }
}
