//! Ce que la session sait de « Qui regarde ? » HORS de l'ouverture (`usePickerListing`) :
//! « Changer de profil » a-t-il un sens (`useProfileMenuItems` : deux profils au moins, la
//! famille le permet), et l'interrupteur « Demander qui regarde à l'ouverture » de Réglages ›
//! Famille (`useAskAtLaunch`) — avec un serveur ET en direct. Relu à chaque changement de session,
//! et au retour de l'app au premier plan (`foreground.rs`, au plus une fois par minute).
use std::time::Instant;

use gpui::{App, AppContext, Context, Entity, Global, Subscription};
use tentacle_client::{
    AccountsIntent, DirectAccountsIntent, FamilyAnswer, FamilyIntent, FamilySessionAnswer, FamilySessionIntent,
    PickerStay,
};
use tentacle_gpui_kit::{connectivity, engine, session};

use super::face::{self, Face};
use super::ops::{self, Mode};

/// L'état de « Qui regarde ? » pour la session en cours.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ProfileOffer {
    /// « Changer de profil » a un sens (deux tuiles, la famille le permet).
    pub can_switch: bool,
    /// L'administration le permet à l'ouverture (sinon la ligne le dit, sans interrupteur).
    pub allowed: bool,
    /// La ligne de Réglages existe (l'administration le fait proposer d'office).
    pub asked: bool,
    /// L'interrupteur : l'appareil demande à la prochaine ouverture.
    pub proposes: bool,
    /// Le profil retenu par « Ne plus proposer », s'il vaut encore.
    pub stay_name: Option<String>,
    /// Le profil en cours (celui que « éteint » retient) : son identifiant, s'il a un code.
    pub current: Option<(String, bool)>,
    /// Session d'un profil (pas celle du compte) : la ligne n'existe pas.
    pub profile_session: bool,
    /// Le profil en cours a une photo (avec un serveur ; `None` en direct : on ne sait pas).
    pub has_photo: Option<bool>,
    /// Le sujet en cours tel que la barre le montre (nom, photo, invité).
    pub face: Option<Face>,
    /// La photo de chaque profil de la liste (identifiant → adresse), pour les ronds de
    /// Réglages › Famille (`ProfileRow` → `FamilyAvatar`).
    pub photos: Vec<(String, String)>,
    /// Tous les profils, si l'on peut en changer (les visages du menu du compte).
    pub tiles: Vec<super::model::Tile>,
    /// La tuile du profil en cours (son rond dans les Réglages d'Octave).
    pub current_tile: Option<super::model::Tile>,
    /// « Gérer les profils » s'offre ici (`manageTarget`).
    pub manages: bool,
}

#[derive(Default)]
struct Offers {
    key: Option<(Mode, String)>,
    offer: Option<ProfileOffer>,
    /// La dernière relecture lancée : le retour au premier plan n'en relance pas une plus tôt
    /// qu'une minute après (`foreground::due`).
    read_at: Option<Instant>,
}

impl Global for Offers {}

struct Watcher {
    _session: Subscription,
}

struct WatcherHandle(#[allow(dead_code)] Entity<Watcher>);

impl Global for WatcherHandle {}

pub fn install(cx: &mut App) {
    cx.set_global(Offers::default());
    let watcher = cx.new(|cx: &mut Context<Watcher>| Watcher {
        _session: session::observe(cx, |_, cx| follow(cx)),
    });
    cx.set_global(WatcherHandle(watcher));
    // Une session déjà là au branchement (relue, posée par le banc) : l'offre se lit aussi.
    cx.defer(follow);
}

/// La vue se réveille quand l'offre change.
pub fn observe<V: 'static>(
    cx: &mut Context<V>,
    mut on_change: impl FnMut(&mut V, &mut Context<V>) + 'static,
) -> Subscription {
    cx.observe_global::<Offers>(move |view, cx| on_change(view, cx))
}

/// L'offre de la session en cours ; `None` : pas encore lue (ou pas de session).
pub fn current(cx: &App) -> Option<ProfileOffer> {
    cx.try_global::<Offers>().and_then(|offers| offers.offer.clone())
}

fn follow(cx: &mut App) {
    let key = session::view(cx).map(|view| (super::mode_of(cx), view.user_id));
    let offers = cx.default_global::<Offers>();
    if offers.key == key {
        return;
    }
    offers.key = key.clone();
    offers.offer = None;
    // Un autre compte (ou personne) : la photo d'avant n'est plus la sienne.
    face::publish(None, false, cx);
    face::publish_others(&[], cx);
    // La langue du compte, une fois par lancement (`fetchInterfaceLanguage`).
    if key.is_some() {
        crate::auth::account_language::pull_once(cx);
    }
    reread(cx);
}

/// Relit l'offre. En direct, le compte se relit aussi chez Jellyfin (nom, PHOTO — D-24 : une photo
/// posée ailleurs après la mémorisation du compte n'arrivait jamais), puis l'offre de nouveau.
fn reread(cx: &mut App) {
    refresh(cx);
    let direct = cx
        .try_global::<Offers>()
        .and_then(|offers| offers.key.as_ref())
        .is_some_and(|(mode, _)| *mode == Mode::Direct);
    if direct {
        let client = engine::client(cx);
        cx.spawn(async move |cx| {
            let _ = client
                .ask(AccountsIntent::Direct(DirectAccountsIntent::DirectRefresh))
                .await;
            cx.update(refresh);
        })
        .detach();
    }
}

/// L'app revient au premier plan (`foreground.rs`) : l'offre se relit — une photo changée depuis un
/// autre appareil, la session restée ouverte, paraît sans redémarrage —, au plus une fois par minute
/// et jamais hors ligne (rien de neuf à lire).
pub(super) fn foreground(cx: &mut App) {
    let due = cx
        .try_global::<Offers>()
        .is_some_and(|offers| offers.key.is_some() && super::foreground::due(offers.read_at, Instant::now()));
    if due && !connectivity::offline(cx) {
        reread(cx);
    }
}

/// L'app redevient visible (le rideau levé) : l'invitation de la galerie se repose la question.
pub fn reconsider(cx: &mut App) {
    // La porte des nouveautés d'abord ; l'invitation de la galerie passe après elle.
    crate::whats_new::consider(cx);
    let Some(user) = cx
        .try_global::<Offers>()
        .and_then(|offers| offers.key.clone())
        .map(|key| key.1)
    else {
        return;
    };
    if let Some(offer) = current(cx).filter(|offer| !offer.profile_session) {
        crate::avatars::invite::consider(user, offer.has_photo, true, cx);
    }
}

/// La photo d'un profil de la liste en cours (avec un serveur), s'il en a une.
pub fn photo_of(user_id: &str, cx: &App) -> Option<String> {
    current(cx)?
        .photos
        .into_iter()
        // Avec un serveur, l'identifiant du compte ; en direct, la clé de l'appareil (`serveur:compte`).
        .find(|(id, _)| {
            id.eq_ignore_ascii_case(user_id)
                || id
                    .rsplit_once(':')
                    .is_some_and(|(_, user)| user.eq_ignore_ascii_case(user_id))
        })
        .map(|(_, url)| url)
}

/// Relit l'offre (après un choix, un réglage).
pub fn refresh(cx: &mut App) {
    let Some(key) = cx.try_global::<Offers>().and_then(|offers| offers.key.clone()) else {
        return;
    };
    cx.default_global::<Offers>().read_at = Some(Instant::now());
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let read = read(client, key.0, key.1.clone()).await;
        cx.update(|cx| {
            let offers = cx.default_global::<Offers>();
            if offers.key.as_ref() == Some(&key) {
                offers.offer = read.clone();
                let profile_session = read.as_ref().is_some_and(|offer| offer.profile_session);
                face::publish(read.as_ref().and_then(|offer| offer.face.as_ref()), profile_session, cx);
                face::publish_others(read.as_ref().map_or(&[], |offer| &offer.tiles), cx);
                cx.refresh_windows();
                // L'invitation unique de la galerie (un compte sans photo, une fois par appareil).
                if let Some(offer) = read.filter(|offer| !offer.profile_session) {
                    crate::avatars::invite::consider(key.1.clone(), offer.has_photo, true, cx);
                }
            }
        });
    })
    .detach();
}

async fn read(client: tentacle_client::Client, mode: Mode, user: String) -> Option<ProfileOffer> {
    // Hors ligne : la dernière famille gardée sur la machine (la séance de profil se sait sans réseau).
    let listing = match ops::listing(client.clone(), mode).await {
        Ok(listing) => listing,
        Err(_) => ops::kept_listing(&client, mode).await?,
    }
    .for_session(Some(&user));
    let current = listing.tiles.iter().find(|tile| tile.current);
    let current_pair = current.map(|tile| (tile.id.clone(), tile.has_pin));
    let enough = listing.tiles.len() >= 2;
    let stay_named = |id: &str| {
        listing
            .tiles
            .iter()
            .find(|tile| tile.id == id)
            .map(|tile| tile.name.clone())
    };
    let profile_session = listing.profile_session(Some(&user));
    let photos: Vec<(String, String)> = listing
        .tiles
        .iter()
        .filter_map(|tile| Some((tile.id.clone(), tile.photo.clone()?)))
        .collect();
    Some(match listing.setting {
        Some(setting) => ProfileOffer {
            can_switch: setting.picker_required && enough,
            allowed: setting.allowed,
            asked: setting.asked,
            proposes: setting.proposes,
            stay_name: setting.stay_profile_id.as_deref().and_then(stay_named),
            current: current_pair,
            profile_session,
            has_photo: current.map(|tile| tile.photo.is_some()),
            // `personalColorOf` : la famille à montrer, c'est « Qui regarde ? » qui se pose.
            face: current.map(|tile| Face::of(tile, profile_session || setting.picker_required)),
            photos: photos.clone(),
            tiles: if setting.picker_required && enough {
                listing.tiles.clone()
            } else {
                Vec::new()
            },
            current_tile: current.cloned(),
            manages: listing.manager.is_some(),
        },
        // En direct : dès deux comptes ; « Ne plus proposer » retient le compte en cours.
        None => ProfileOffer {
            can_switch: enough,
            allowed: true,
            asked: enough,
            proposes: !listing.stay.unwrap_or(false),
            stay_name: listing
                .stay
                .unwrap_or(false)
                .then(|| current.map(|tile| tile.name.clone()))
                .flatten(),
            current: current_pair,
            profile_session: false,
            has_photo: None,
            // En direct, les comptes de l'appareil tiennent lieu de famille dès qu'ils sont deux.
            face: current.map(|tile| Face::of(tile, enough)),
            photos: photos.clone(),
            tiles: if enough { listing.tiles.clone() } else { Vec::new() },
            current_tile: current.cloned(),
            manages: listing.manager.is_some(),
        },
    })
}

/// L'interrupteur de Réglages › Famille : allumé, l'appareil propose de nouveau ; éteint, il
/// retient le profil en cours. Puis l'offre se relit.
pub fn set_asks(on: bool, cx: &mut App) {
    let Some(offer) = current(cx) else { return };
    let mode = super::mode_of(cx);
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let _ = match mode {
            Mode::Server => {
                let stay = (!on)
                    .then(|| offer.current.clone())
                    .flatten()
                    .map(|(profile_id, has_pin)| PickerStay { profile_id, has_pin });
                let intent = FamilySessionIntent::PickerSetLaunch { stay };
                client
                    .ask(FamilyIntent::Session(Box::new(intent)))
                    .await
                    .map(|answer| matches!(answer, FamilyAnswer::Session(FamilySessionAnswer::PickerSetLaunch(_))))
            }
            Mode::Direct => client
                .ask(AccountsIntent::Direct(DirectAccountsIntent::DirectSetStay {
                    remember: !on,
                }))
                .await
                .map(|_| true),
        };
        cx.update(refresh);
    })
    .detach();
}
