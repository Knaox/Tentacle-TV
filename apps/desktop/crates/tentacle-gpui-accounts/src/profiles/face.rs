//! Le VISAGE du sujet en cours, posé dans la session du kit pour la barre et le menu du compte
//! (`UserAvatarMenu.tsx`) : en séance d'un PROFIL, son rond (`FamilyAvatar` : la photo de son
//! `imageTag`, sinon l'initiale) et l'en-tête « Profil de la famille » / « Profil invité »
//! (`ProfileMenuHeader`) ; en session personnelle, la photo du compte (`useAvatarUpload`).
//! Lu dans la tuile EN COURS de « Qui regarde ? » (le moteur y met l'adresse de la photo), avec
//! les deux TEINTES du rond (`useAccountFaceColor`, REC-26) quand la règle partagée les donne.
use std::rc::Rc;

use gpui::{App, Rgba};
use tentacle_gpui_kit::session::{self, ProfileFace, ProfileSession};

use super::model::Tile;

/// Ce que la barre montre du sujet en cours.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Face {
    pub name: String,
    pub photo: Option<String>,
    pub guest: bool,
    /// Les teintes du rond ; `None` : le neutre (pas de famille à montrer).
    pub stops: Option<(Rgba, Rgba)>,
}

impl Face {
    /// `colored` : la règle partagée (`faceColorOf`) — la séance d'un profil, ou une famille d'au
    /// moins deux profils (`pickerRequired`) ; sinon le rond reste neutre.
    pub fn of(tile: &Tile, colored: bool) -> Self {
        Self {
            name: tile.name.clone(),
            photo: tile.photo.clone(),
            guest: tile.guest,
            stops: colored.then_some((tile.stops[0], tile.stops[1])),
        }
    }
}

/// Les AUTRES profils, pour le menu du compte (`session::other_faces`) : la liste que « Qui regarde ? »
/// montre déjà, sans celui en cours ni les comptes déconnectés d'ici ; un clic y ouvre le sien.
pub fn publish_others(tiles: &[Tile], cx: &mut App) {
    let faces = tiles
        .iter()
        .filter(|tile| !tile.current && !tile.signed_out)
        .map(|tile| {
            let id = tile.id.clone();
            ProfileFace {
                id: tile.id.clone().into(),
                name: tile.name.clone().into(),
                photo: tile.photo.clone(),
                stops: (tile.stops[0], tile.stops[1]),
                open: Rc::new(move |window, cx| super::switch::open_on(Some(id.clone()), window, cx)),
            }
        })
        .collect();
    session::set_other_faces(faces, cx);
}

/// Pose (ou retire) la photo et la séance de profil dans la session du kit — seulement ce qui
/// change : chaque écriture réveille les vues qui observent la session.
pub fn publish(face: Option<&Face>, profile_session: bool, cx: &mut App) {
    let photo = face.and_then(|face| face.photo.clone());
    // La séance d'un profil se pose d'après `profile_session` SEUL : sans visage (tuile introuvable,
    // liste pas encore relue), elle reste une séance de profil — le hors ligne, l'administration,
    // le jumelage s'y taisent quand même (D-34, relevé de `parcourir`).
    let profile = profile_session.then(|| ProfileSession {
        name: face.map(|face| face.name.clone()).unwrap_or_default(),
        guest: face.is_some_and(|face| face.guest),
    });
    if session::account_photo(cx) != photo {
        session::set_account_photo(photo, cx);
    }
    let stops = face.and_then(|face| face.stops);
    if session::account_face_stops(cx) != stops {
        session::set_account_face_stops(stops, cx);
    }
    if session::profile_session(cx) != profile {
        session::set_profile_session(profile, cx);
    }
}
