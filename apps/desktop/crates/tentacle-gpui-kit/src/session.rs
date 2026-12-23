//! La SESSION vue de l'interface : qui est connecté (ou personne), et ce que le serveur sait
//! faire. C'est le MOTEUR qui la tient ; ce module en garde l'image pour les vues.
//!
//! ```ignore
//! match session::status(cx) { SessionStatus::SignedIn(view) => …, SessionStatus::SignedOut => …, SessionStatus::Unknown => … }
//! // Une page qui dépend du compte se redemande quand il change :
//! self._session = session::observe(cx, |page, cx| page.reload(cx));
//! ```
//!
//! Les CAPACITÉS du serveur décident de ce qui s'affiche (`session::features(cx)`), jamais un
//! numéro de version.
use std::rc::Rc;

use gpui::{App, Context, Global, SharedString, Subscription, Window};
use tentacle_client::{FeaturesView, SessionView};

/// Où en est la session.
#[derive(Clone, Debug, PartialEq)]
pub enum SessionStatus {
    /// Le moteur n'a pas encore relu la session du lancement précédent.
    Unknown,
    SignedOut,
    SignedIn(SessionView),
}

struct SessionState {
    status: SessionStatus,
    features: Option<FeaturesView>,
    profile: Option<ProfileSession>,
    /// L'adresse de la PHOTO du compte (ou du profil ouvert), posée par `comptes`.
    photo: Option<String>,
    /// Les deux couleurs du rond du compte (`useAccountFaceColor`), posées par `comptes`.
    face_stops: Option<(gpui::Rgba, gpui::Rgba)>,
    /// Les AUTRES visages de la maison, pour le menu du compte.
    others: Vec<ProfileFace>,
}

/// Le geste d'un visage.
pub type OpenProfile = Rc<dyn Fn(&mut Window, &mut App)>;

/// Un autre profil de la maison, tel que le menu du compte le montre : un clic l'ouvre (son code
/// demandé s'il en a un).
#[derive(Clone)]
pub struct ProfileFace {
    pub id: SharedString,
    pub name: SharedString,
    pub photo: Option<String>,
    /// Les deux teintes de son rond, sans photo.
    pub stops: (gpui::Rgba, gpui::Rgba),
    pub open: OpenProfile,
}

/// La séance d'un PROFIL de la Famille (posée par `comptes` quand un profil est ouvert sur cet
/// appareil) : elle regarde et n'administre rien — le menu du compte tait l'administration, le
/// jumelage, « Sur cet appareil », le hors ligne et la déconnexion (`profileSessionRefusals`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProfileSession {
    pub name: String,
    /// Un INVITÉ : l'aide (ses tickets) lui est aussi refusée.
    pub guest: bool,
}

impl Global for SessionState {}

pub(crate) fn install(cx: &mut App) {
    cx.set_global(SessionState {
        status: SessionStatus::Unknown,
        features: None,
        profile: None,
        photo: None,
        face_stops: None,
        others: Vec::new(),
    });
}

pub fn status(cx: &App) -> SessionStatus {
    cx.global::<SessionState>().status.clone()
}

/// Le compte connecté, s'il y en a un.
pub fn view(cx: &App) -> Option<SessionView> {
    match &cx.global::<SessionState>().status {
        SessionStatus::SignedIn(view) => Some(view.clone()),
        _ => None,
    }
}

/// Ce que le serveur déclare savoir faire ; `None` tant qu'on ne sait pas.
pub fn features(cx: &App) -> Option<FeaturesView> {
    cx.global::<SessionState>().features.clone()
}

/// La session a changé (le moteur l'a dit) : posé par le pont du moteur et par la coquille au
/// démarrage. Les réponses gardées en cache étaient celles d'un AUTRE compte : oubliées.
pub fn set_status(session: Option<SessionView>, cx: &mut App) {
    let status = session.map_or(SessionStatus::SignedOut, SessionStatus::SignedIn);
    if cx.global::<SessionState>().status == status {
        return;
    }
    crate::engine::invalidate_all(cx);
    cx.global_mut::<SessionState>().status = status;
}

/// L'adresse de la photo du compte (`useAvatarUpload` : `…/Users/<id>/Images/Primary?maxWidth=160…`),
/// donnée par le moteur à `comptes` ; `None` : pas de photo, le rond montre l'initiale.
pub fn account_photo(cx: &App) -> Option<String> {
    cx.global::<SessionState>().photo.clone()
}

/// Le DÉGRADÉ de l'initiale du rond du compte (barre et menu, `useAccountFaceColor.ts`) : la couleur
/// que « Qui regarde ? » donne au sujet — séance d'un profil : la sienne ; session personnelle d'une
/// famille d'au moins deux profils : celle du profil du compte. `None` : le neutre.
pub fn account_face_stops(cx: &App) -> Option<(gpui::Rgba, gpui::Rgba)> {
    cx.global::<SessionState>().face_stops
}

/// `comptes` pose les couleurs du rond (`profiles/face.rs`) ; la coquille les lit (`account_face.rs`).
pub fn set_account_face_stops(stops: Option<(gpui::Rgba, gpui::Rgba)>, cx: &mut App) {
    if cx.global::<SessionState>().face_stops != stops {
        cx.global_mut::<SessionState>().face_stops = stops;
    }
}

/// Les autres profils de la maison ; vide : pas de famille, ou pas encore lue.
pub fn other_faces(cx: &App) -> Vec<ProfileFace> {
    cx.global::<SessionState>().others.clone()
}

/// Qui tient « Qui regarde ? » les pose, avec ce qu'il a DÉJÀ lu : aucune requête pour un menu.
pub fn set_other_faces(faces: Vec<ProfileFace>, cx: &mut App) {
    cx.global_mut::<SessionState>().others = faces;
}

/// `comptes` pose la photo du compte (à la séance, et après un changement de photo).
pub fn set_account_photo(photo: Option<String>, cx: &mut App) {
    cx.global_mut::<SessionState>().photo = photo;
}

/// La séance d'un profil de la Famille, s'il y en a une ouverte.
pub fn profile_session(cx: &App) -> Option<ProfileSession> {
    cx.global::<SessionState>().profile.clone()
}

/// Un profil s'ouvre (ou se referme : `None`) — `comptes` seul l'appelle.
pub fn set_profile_session(profile: Option<ProfileSession>, cx: &mut App) {
    cx.global_mut::<SessionState>().profile = profile;
}

pub fn set_features(features: Option<FeaturesView>, cx: &mut App) {
    cx.global_mut::<SessionState>().features = features;
}

/// La même chose hors d'une vue (la coquille : la photo du compte gardée pour le hors ligne).
pub fn observe_app(cx: &mut App, mut on_change: impl FnMut(&mut App) + 'static) {
    cx.observe_global::<SessionState>(move |cx| on_change(cx)).detach();
}

/// La vue se réveille quand la session ou les fonctions du serveur changent.
pub fn observe<V: 'static>(
    cx: &mut Context<V>,
    mut on_change: impl FnMut(&mut V, &mut Context<V>) + 'static,
) -> Subscription {
    cx.observe_global::<SessionState>(move |view, cx| on_change(view, cx))
}
