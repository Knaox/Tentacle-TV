//! La PAGE des réglages, son état : ce que le moteur dit exister ici (`accounts/settingsHere`), la
//! rubrique de l'adresse, la recherche, les replis ouverts. Le dessin : `view.rs` ; les lignes : `rows.rs`.
use std::collections::BTreeMap;

use gpui::{AppContext, Context, Entity, Subscription, Window};
use tentacle_client::{SettingsHere, WideSettingsSearchHit};
use tentacle_gpui_kit::carry::pane::Pane;
use tentacle_gpui_kit::components::{InputEvent, InputState};
use tentacle_gpui_kit::engine::{self, QueryKey, Resource};
use tentacle_gpui_kit::{i18n, page, route, session, t};

use super::catalog::{facts, facts_key, here};

const FRESH: std::time::Duration = std::time::Duration::from_secs(30);

pub(super) fn text_of(ns: &str, key: &str) -> String {
    i18n::tr(&format!("{ns}:{key}"))
}

/// Le compte de la session (son identifiant) : ce que la page a demandé pour lui.
fn account_of(cx: &gpui::App) -> Option<String> {
    session::view(cx).map(|view| view.user_id)
}

pub struct SettingsPage {
    pub(super) section: Option<String>,
    account: Option<String>,
    pub(super) here: Resource<SettingsHere>,
    pub(super) query: Entity<InputState>,
    pub(super) hits: Resource<Vec<WideSettingsSearchHit>>,
    /// Les documents du compte que les lignes règlent (`docs.rs`).
    pub(super) docs: super::docs::Docs,
    /// Langues › pistes par bibliothèque (sa vue : son brouillon, ses menus).
    pub(super) tracks: Entity<super::library_tracks::LibraryTracks>,
    /// Compte et sécurité › « Mot de passe » (ses champs).
    pub(super) password: Entity<super::password::PasswordForm>,
    /// Le réveil de la fenêtre quand le catalogue arrive (`wake.rs`).
    _wake: gpui::Task<()>,
    pub(super) pane: Pane,
    _subscriptions: [Subscription; 3],
    /// « Je comprends… » cochée avant « Dissoudre la famille ».
    pub(super) dissolve_understood: bool,
    /// Les replis « Avancé » ouverts (par groupe).
    pub(super) open_folds: std::collections::BTreeSet<String>,
    /// La page n'a pas la place du sommaire à côté (relu à chaque rendu).
    pub(super) narrow: bool,
    /// Le titre à l'essai de « Quand un film est à l'écran ».
    pub(super) tried: Option<String>,
    /// Le profil de la famille dont le panneau est ouvert.
    pub(super) family_open: Option<String>,
    /// Les bascules de chaque interrupteur (son glissement rejoue).
    pub(super) flips: BTreeMap<&'static str, usize>,
    /// Le numéro de la dernière retouche des réglages de lecture (seule la dernière s'écrit).
    pub(super) playback_writes: u64,
    /// « Gestion verrouillée » (séance d'un profil) : son code, son refus, l'attente.
    pub(super) manage_pin: crate::auth::Secret,
    pub(super) manage_error: Option<String>,
    pub(super) manage_busy: bool,
}

fn here_key(facts: &tentacle_client::DeviceSettingsFacts) -> QueryKey {
    QueryKey::new("settings.here", &facts_key(facts))
}

/// Les réglages qu'on vise (le menu du compte) : leur catalogue, et ce que montre leur première rubrique.
pub(super) fn prepare(cx: &mut gpui::App) {
    prepare_here(cx);
    super::docs::prepare(cx);
}

/// Le catalogue seul : sans lui, la page n'a ni sommaire ni titre à montrer.
fn prepare_here(cx: &mut gpui::App) {
    let facts = facts(
        crate::profiles::offer::current(cx).as_ref(),
        tentacle_gpui_kit::glass::setting::setting_on(cx),
    );
    engine::prefetch(cx, here_key(&facts), FRESH, move |client| here(client, facts));
}

/// À chaque compte ouvert, le catalogue et les lignes de « Lecture » se lisent une fois quand l'app se tait (quatre
/// petites demandes) : la page s'ouvre alors toute dessinée, même la première fois, même loin du serveur.
pub(super) fn keep_ready(cx: &mut gpui::App) {
    let reading = std::cell::RefCell::new(None);
    session::observe_app(cx, move |cx| {
        let known = session::features(cx).is_some_and(|features| features.settled);
        if session::view(cx).is_none() || !known {
            return;
        }
        *reading.borrow_mut() = Some(cx.spawn(async move |cx| {
            tentacle_gpui_kit::activity::calm(cx).await;
            cx.update(|cx| {
                prepare_here(cx);
                super::docs::prepare_rows(cx);
            });
        }));
    });
}

impl SettingsPage {
    pub fn new(section: Option<String>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        // « Changer la photo » (menu du compte) : `/settings/security#photo` ouvre la galerie ;
        // `#photo-invite` : l'invitation unique.
        let anchor = route::current(cx).hash;
        if let Some(mode) = match anchor.as_str() {
            "photo" => Some(crate::avatars::GalleryMode::Change),
            "photo-invite" => Some(crate::avatars::GalleryMode::Invite),
            _ => None,
        } {
            cx.defer(move |cx| crate::avatars::open(mode, cx));
        }
        let facts = facts(
            crate::profiles::offer::current(cx).as_ref(),
            tentacle_gpui_kit::glass::setting::setting_on(cx),
        );
        let query = cx.new(|cx| InputState::new(window, cx).placeholder(t!("mueSettings:search")));
        let subscriptions = [
            cx.subscribe(&query, |page, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    page.search(cx);
                }
            }),
            // Le compte change (profil) : ce qui existe ici aussi. Une simple notification de la
            // session (le même compte) ne redemande rien : elle couperait la demande en cours.
            session::observe(cx, |page, cx| {
                let account = account_of(cx);
                if page.account != account {
                    page.account = account;
                    page.refresh_here(cx);
                }
            }),
            // « Changer de profil », « Qui regarde ? » à l'ouverture : ce que l'offre dit change.
            crate::profiles::offer::observe(cx, |page, cx| page.refresh_here(cx)),
        ];
        let docs = super::docs::Docs::load(section.as_deref(), cx);
        // Les pistes par bibliothèque n'attendent que chez elles.
        let tracks = if section.as_deref() == Some("languages") {
            cx.new(super::library_tracks::LibraryTracks::new)
        } else {
            tentacle_gpui_kit::activity::aside(|| cx.new(super::library_tracks::LibraryTracks::new))
        };
        Self {
            section,
            account: account_of(cx),
            here: Resource::cached(
                cx,
                here_key(&facts),
                FRESH,
                |page| &mut page.here,
                move |client| here(client, facts),
            ),
            query,
            hits: Resource::idle(),
            docs,
            tracks,
            password: super::password::password_form(window, cx),
            flips: BTreeMap::new(),
            playback_writes: 0,
            manage_pin: crate::auth::Secret::new(window, cx),
            manage_error: None,
            manage_busy: false,
            open_folds: Default::default(),
            narrow: false,
            tried: None,
            family_open: None,
            dissolve_understood: false,
            _wake: crate::wake::wake_when(cx, |page: &Self| !page.here.is_loading()),
            pane: Pane::new("settings-scroll", &page::scroll(cx), Self::content, cx),
            _subscriptions: subscriptions,
        }
    }

    pub(super) fn typed(&self, cx: &Context<Self>) -> String {
        self.query.read(cx).value().trim().to_owned()
    }
}
