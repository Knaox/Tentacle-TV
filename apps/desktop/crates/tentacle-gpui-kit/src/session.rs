//! La SESSION vue de l'interface : qui est connecté (ou personne), et ce que le serveur sait
//! faire. C'est le MOTEUR qui la tient ; ce module en garde l'image pour les vues.
//!
//! ```ignore
//! match session::status(cx) { SessionStatus::SignedIn(view) => …, SessionStatus::SignedOut => …, SessionStatus::Unknown => … }
//! // Une page qui dépend du compte se redemande quand il change :
//! self._session = session::observe(cx, |page, cx| page.reload(cx));
//! ```
//!
//! Les VISAGES (photo du compte, couleurs de son rond, autres profils) se suivent à part
//! (`observe_faces`) : ils ne changent rien de ce qu'une page a demandé. Posés avec la séance, chacun
//! réveillait toutes les pages, qui se redemandaient en entier au serveur (24/12 : l'accueil lu trois fois à
//! chaque lancement).
//!
//! Les CAPACITÉS du serveur décident de ce qui s'affiche (`session::features(cx)`), jamais un
//! numéro de version.
use std::rc::Rc;

use gpui::{App, Context, Global, SharedString, Subscription, Window};
use tentacle_client::{FeaturesView, SessionMode, SessionView};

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
}

/// Ce que montrent le rond et le menu du compte.
#[derive(Default)]
struct Faces {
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
impl Global for Faces {}

pub(crate) fn install(cx: &mut App) {
    cx.set_global(SessionState {
        status: SessionStatus::Unknown,
        features: None,
        profile: None,
    });
    cx.set_global(Faces::default());
}

pub fn status(cx: &App) -> SessionStatus {
    cx.global::<SessionState>().status.clone()
}

/// La session parle-t-elle à Jellyfin en direct, sans serveur Tentacle ?
pub fn direct(cx: &App) -> bool {
    view(cx).is_some_and(|view| view.mode == SessionMode::Direct)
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

/// À qui sont les réponses : le serveur et le compte. Un nom ou un droit qui change n'en fait pas un autre.
fn identity(status: &SessionStatus) -> Option<(&str, &str)> {
    match status {
        SessionStatus::SignedIn(view) => Some((&view.server_url, &view.user_id)),
        _ => None,
    }
}

/// La session a changé (le moteur l'a dit) : posé par le pont du moteur et par la coquille au
/// démarrage. Les réponses gardées en cache étaient celles d'un AUTRE compte : oubliées.
pub fn set_status(session: Option<SessionView>, cx: &mut App) {
    let status = session.map_or(SessionStatus::SignedOut, SessionStatus::SignedIn);
    let before = &cx.global::<SessionState>().status;
    if *before == status {
        return;
    }
    if identity(before) != identity(&status) {
        crate::engine::change_owner();
    }
    log::debug!(target: "session", "la séance change, on relit tout");
    crate::engine::invalidate_all(cx);
    cx.global_mut::<SessionState>().status = status;
}

/// L'adresse de la photo du compte (`useAvatarUpload` : `…/Users/<id>/Images/Primary?maxWidth=160…`),
/// donnée par le moteur à `comptes` ; `None` : pas de photo, le rond montre l'initiale.
pub fn account_photo(cx: &App) -> Option<String> {
    cx.global::<Faces>().photo.clone()
}

/// Le DÉGRADÉ de l'initiale du rond du compte (barre et menu, `useAccountFaceColor.ts`) : la couleur
/// que « Qui regarde ? » donne au sujet — séance d'un profil : la sienne ; session personnelle d'une
/// famille d'au moins deux profils : celle du profil du compte. `None` : le neutre.
pub fn account_face_stops(cx: &App) -> Option<(gpui::Rgba, gpui::Rgba)> {
    cx.global::<Faces>().face_stops
}

/// `comptes` pose les couleurs du rond (`profiles/face.rs`) ; la coquille les lit (`account_face.rs`).
pub fn set_account_face_stops(stops: Option<(gpui::Rgba, gpui::Rgba)>, cx: &mut App) {
    if cx.global::<Faces>().face_stops != stops {
        cx.global_mut::<Faces>().face_stops = stops;
    }
}

/// Les autres profils de la maison ; vide : pas de famille, ou pas encore lue.
pub fn other_faces(cx: &App) -> Vec<ProfileFace> {
    cx.global::<Faces>().others.clone()
}

/// Qui tient « Qui regarde ? » les pose, avec ce qu'il a DÉJÀ lu : aucune requête pour un menu.
pub fn set_other_faces(faces: Vec<ProfileFace>, cx: &mut App) {
    cx.global_mut::<Faces>().others = faces;
}

/// `comptes` pose la photo du compte (à la séance, et après un changement de photo).
pub fn set_account_photo(photo: Option<String>, cx: &mut App) {
    cx.global_mut::<Faces>().photo = photo;
}

/// La séance d'un profil de la Famille, s'il y en a une ouverte.
pub fn profile_session(cx: &App) -> Option<ProfileSession> {
    cx.global::<SessionState>().profile.clone()
}

/// Un profil s'ouvre (ou se referme : `None`) — `comptes` seul l'appelle.
pub fn set_profile_session(profile: Option<ProfileSession>, cx: &mut App) {
    if cx.global::<SessionState>().profile != profile {
        cx.global_mut::<SessionState>().profile = profile;
    }
}

pub fn set_features(features: Option<FeaturesView>, cx: &mut App) {
    note_answer(features.as_ref());
    // Redites à l'identique (le serveur a répondu ce qu'on savait déjà) : personne n'a rien à relire.
    if cx.global::<SessionState>().features != features {
        log::debug!(target: "session", "ce que sait faire le serveur : {features:?}");
        cx.global_mut::<SessionState>().features = features;
    }
}

thread_local! {
    /// Ce qui attend que le serveur ait dit ce qu'il sait faire (`answered`).
    static WAITING: std::cell::RefCell<Vec<std::task::Waker>> = const { std::cell::RefCell::new(Vec::new()) };
    static ANSWERED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Le serveur a-t-il dit ce qu'il sait faire (ou la séance n'en a-t-elle pas besoin) ?
pub(crate) fn server_known(cx: &App) -> bool {
    view(cx).is_none() || features(cx).is_some_and(|view| view.settled)
}

/// Attend que le serveur ait dit ce qu'il sait faire. Au lancement, ce qu'une page demande avant se
/// redemande après : sa première demande est toujours jetée.
pub(crate) async fn answered() {
    std::future::poll_fn(|cx| {
        if ANSWERED.get() {
            return std::task::Poll::Ready(());
        }
        WAITING.with_borrow_mut(|waiting| waiting.push(cx.waker().clone()));
        std::task::Poll::Pending
    })
    .await
}

fn note_answer(features: Option<&FeaturesView>) {
    ANSWERED.set(features.is_some_and(|view| view.settled));
    if ANSWERED.get() {
        for waker in WAITING.take() {
            waker.wake();
        }
    }
}

/// La même chose hors d'une vue (la coquille : la photo du compte gardée pour le hors ligne).
pub fn observe_app(cx: &mut App, mut on_change: impl FnMut(&mut App) + 'static) {
    cx.observe_global::<SessionState>(move |cx| on_change(cx)).detach();
}

/// Comme `observe_app`, pour qui suit aussi les visages (la photo du compte).
pub fn observe_faces_app(cx: &mut App, on_change: impl Fn(&mut App) + Clone + 'static) {
    let faces = on_change.clone();
    observe_app(cx, on_change);
    cx.observe_global::<Faces>(move |cx| faces(cx)).detach();
}

/// Comme `observe`, pour une vue qui MONTRE les visages (la colonne, le rond d'Octave).
pub fn observe_faces<V: 'static>(
    cx: &mut Context<V>,
    on_change: impl Fn(&mut V, &mut Context<V>) + Clone + 'static,
) -> Subscription {
    let faces = on_change.clone();
    let session = observe(cx, on_change);
    Subscription::join(session, cx.observe_global::<Faces>(move |view, cx| faces(view, cx)))
}

/// La vue se réveille quand la session ou les fonctions du serveur changent.
pub fn observe<V: 'static>(
    cx: &mut Context<V>,
    mut on_change: impl FnMut(&mut V, &mut Context<V>) + 'static,
) -> Subscription {
    cx.observe_global::<SessionState>(move |view, cx| on_change(view, cx))
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use gpui::AppContext as _;

    use super::*;

    #[gpui::test]
    fn a_photo_does_not_wake_the_pages_that_follow_the_session(cx: &mut gpui::TestAppContext) {
        let (pages, column) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)));
        let (page, bar) = (pages.clone(), column.clone());
        let kept = cx.update(|cx| {
            install(cx);
            cx.new(|cx| {
                let page = observe(cx, move |_: &mut Vec<Subscription>, _| page.set(page.get() + 1));
                let faces = observe_faces(cx, move |_: &mut Vec<Subscription>, _| bar.set(bar.get() + 1));
                vec![page, faces]
            })
        });
        cx.update(|cx| set_account_photo(Some("https://serveur.test/moi.jpg".into()), cx));
        cx.run_until_parked();
        assert_eq!((pages.get(), column.get()), (0, 1));
        // Les mêmes fonctions, redites : rien ne bouge.
        cx.update(|cx| set_features(None, cx));
        cx.run_until_parked();
        assert_eq!((pages.get(), column.get()), (0, 1));
        cx.update(|cx| {
            set_profile_session(
                Some(ProfileSession {
                    name: "Banc".into(),
                    guest: true,
                }),
                cx,
            )
        });
        cx.run_until_parked();
        assert_eq!((pages.get(), column.get()), (1, 2), "un profil s'ouvre : tous relisent");
        drop(kept);
    }
}
