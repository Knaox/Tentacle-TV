//! La CONNEXION (`/login`) — « Connectez-vous à votre serveur Tentacle » ; là où le moteur a la
//! connexion directe (compilée, H-11) : « … Jellyfin ou Tentacle ». Un champ unique : le moteur dit
//! ce qu'est l'adresse (`connect/identify`), puis la connexion du serveur Tentacle ou la connexion
//! DIRECTE à Jellyfin (Quick Connect en tête).
//!
//! Les étapes sont la navigation de l'écran ; tout ce qui DÉCIDE (l'adresse, le fournisseur, les
//! refus, la session) est au moteur.
mod choose;
mod direct;
mod direct_form;
pub mod expired;
mod forgot;
mod quick_connect;
pub(crate) mod rapid_code;
mod refusal;
mod register;
mod server_login;

use gpui::{Context, Entity, IntoElement, Render, Subscription, Task, Window, div, prelude::*};
use tentacle_client::{Client, ConnectAnswer, ConnectIntent, EntryStart};
use tentacle_gpui_kit::{activity, engine, t};

pub use register::RegisterPage;

use choose::ChooseServer;
use direct::DirectLogin;
use forgot::ForgotPassword;
use server_login::ServerLogin;

use crate::auth::gate;

/// L'adresse EXACTE du Jellyfin où se connecter avec un autre compte (C-33) : posée par « Qui
/// regarde ? » (un compte sans jeton) ou « Ajouter un membre », lue une fois par la connexion.
/// Sans elle, l'écran repartait du champ vide : le domaine retapé sans son chemin (`…/jellyfin`)
/// menait au serveur de la racine.
#[derive(Default)]
struct PendingDirect(Option<String>);

impl gpui::Global for PendingDirect {}

/// La connexion directe sur CE Jellyfin (adresse exacte, chemin compris).
pub fn sign_in_on(server_url: String, cx: &mut gpui::App) {
    prepare_sign_in_on(server_url, cx);
    tentacle_gpui_kit::route::replace("/login", cx);
}

/// Pose seulement l'adresse que la prochaine connexion lira : quand la session se referme
/// (« Ajouter un membre »), c'est la garde qui mène à la connexion — une seconde navigation
/// croisée laissait la transition en suspens.
pub fn prepare_sign_in_on(server_url: String, cx: &mut gpui::App) {
    cx.default_global::<PendingDirect>().0 = Some(server_url);
}

/// « Bonjour. » ou « Bonsoir. », à l'heure de l'appareil. La nuit, on dit bonsoir jusqu'à 5 heures.
pub(super) fn greeting() -> gpui::SharedString {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs() as i64);
    let hour = hour_at(now, tentacle_gpui_kit::device::tz_offset_minutes());
    t!(if is_evening(hour) {
        "mue:enter.evening"
    } else {
        "mue:enter.morning"
    })
    .into()
}

/// L'heure (0 à 23) à cet instant, dans ce fuseau. PUR.
fn hour_at(seconds: i64, offset_minutes: i32) -> i64 {
    (seconds + i64::from(offset_minutes) * 60)
        .div_euclid(3600)
        .rem_euclid(24)
}

fn is_evening(hour: i64) -> bool {
    !(5..18).contains(&hour)
}

/// Où en est la connexion (ce qu'une étape demande à la page).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    /// Le champ « Jellyfin ou Tentacle ».
    Choose,
    /// Un serveur Tentacle : son compte (`None` : le serveur déjà réglé).
    Server(Option<String>),
    /// Un Jellyfin, en direct.
    Direct(String),
    /// « Mot de passe oublié ? » d'un serveur Tentacle.
    Forgot(Option<String>),
}

enum Stage {
    /// Le moteur n'a pas encore dit par où commencer.
    Resolving,
    Choose(Entity<ChooseServer>),
    Server(Entity<ServerLogin>),
    Direct(Entity<DirectLogin>),
    Forgot(Entity<ForgotPassword>),
}

pub struct LoginPage {
    stage: Stage,
    _step: Option<Subscription>,
    _resolve: Option<Task<()>>,
}

/// La connexion directe à Jellyfin existe-t-elle ici ? Le MOTEUR le dit (`connect/entry`,
/// `directOffered` : compilée ou non, H-11) ; tant qu'il ne l'a pas dit, NON — l'écran parle du
/// seul serveur Tentacle.
#[derive(Default)]
struct DirectOffered(bool);

impl gpui::Global for DirectOffered {}

/// Ce que le moteur a dit du direct (`connect/entry`).
pub(crate) fn direct_offered(cx: &gpui::App) -> bool {
    cx.try_global::<DirectOffered>().is_some_and(|offered| offered.0)
}

/// Par où commence la connexion : le MOTEUR le dit (`connect/entry` › `start`, H-13) — après une
/// session Tentacle, la connexion de CE serveur ; après une session directe, « Qui regarde ? »
/// (rendu `None`) ou la connexion de son Jellyfin ; sinon le champ unique. Rend aussi `directOffered`.
async fn first_step(client: Client) -> (Option<Step>, bool) {
    match client.ask(ConnectIntent::Entry).await {
        Ok(ConnectAnswer::Entry(entry)) => {
            let step = match entry.start {
                EntryStart::Picker => None,
                EntryStart::Server { server_url } => Some(Step::Server(Some(server_url))),
                EntryStart::Direct { server_url, .. } => Some(Step::Direct(server_url)),
                EntryStart::Choose => Some(Step::Choose),
            };
            (step, entry.direct_offered)
        }
        _ => (Some(Step::Choose), false),
    }
}

impl LoginPage {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        crate::auth::enter_gate(cx);
        if !engine::is_installed(cx) {
            let mut page = Self {
                stage: Stage::Resolving,
                _step: None,
                _resolve: None,
            };
            page.show(Step::Choose, window, cx);
            return page;
        }
        // Un autre compte du même Jellyfin : sa connexion directe, tout de suite.
        if let Some(url) = cx.default_global::<PendingDirect>().0.take() {
            let mut page = Self {
                stage: Stage::Resolving,
                _step: None,
                _resolve: None,
            };
            page.show(Step::Direct(url), window, cx);
            return page;
        }
        let client = engine::client(cx);
        let resolve = cx.spawn_in(window, async move |page, cx| {
            let _flight = activity::track();
            let (first, offered) = first_step(client).await;
            let _ = page.update_in(cx, |page, window, cx| {
                cx.set_global(DirectOffered(offered));
                match first {
                    Some(step) => {
                        page.show(step, window, cx);
                        // La page arrive parfois pendant qu'une autre s'efface : la fenêtre se
                        // redessine à coup sûr (`wake.rs`).
                        cx.refresh_windows();
                    }
                    None => tentacle_gpui_kit::route::replace(crate::profiles::PATH, cx),
                }
            });
        });
        Self {
            stage: Stage::Resolving,
            _step: None,
            _resolve: Some(resolve),
        }
    }

    /// Passe à une étape : sa vue neuve (ses champs vides), ses demandes à la page écoutées.
    fn show(&mut self, step: Step, window: &mut Window, cx: &mut Context<Self>) {
        fn follow<V: gpui::EventEmitter<Step> + 'static>(
            view: &Entity<V>,
            window: &mut Window,
            cx: &mut Context<LoginPage>,
        ) -> Subscription {
            cx.subscribe_in(view, window, |page, _, step: &Step, window, cx| {
                page.show(step.clone(), window, cx);
            })
        }
        let (stage, listening) = match step {
            Step::Choose => {
                let view = cx.new(|cx| ChooseServer::new(window, cx));
                let listening = follow(&view, window, cx);
                (Stage::Choose(view), listening)
            }
            Step::Server(url) => {
                let view = cx.new(|cx| ServerLogin::new(url, window, cx));
                let listening = follow(&view, window, cx);
                (Stage::Server(view), listening)
            }
            Step::Direct(url) => {
                let view = cx.new(|cx| DirectLogin::new(url, window, cx));
                let listening = follow(&view, window, cx);
                (Stage::Direct(view), listening)
            }
            Step::Forgot(url) => {
                let view = cx.new(|cx| ForgotPassword::new(url, window, cx));
                let listening = follow(&view, window, cx);
                (Stage::Forgot(view), listening)
            }
        };
        self.stage = stage;
        self._step = Some(listening);
        cx.notify();
    }
}

impl Render for LoginPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        match &self.stage {
            // Le moteur répond d'un trait : la mascotte est déjà là, rien ne clignote.
            Stage::Resolving => gate("resolving", div(), window, cx).into_any_element(),
            Stage::Choose(view) => view.clone().into_any_element(),
            Stage::Server(view) => view.clone().into_any_element(),
            Stage::Direct(view) => view.clone().into_any_element(),
            Stage::Forgot(view) => view.clone().into_any_element(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{hour_at, is_evening};

    #[test]
    fn the_greeting_follows_the_hour_of_the_device() {
        // 23/12/2026, 16 h 30 UTC : 17 h 30 à Paris, 1 h 30 à Tokyo.
        let instant = 1_798_043_400;
        assert_eq!((hour_at(instant, 60), hour_at(instant, 540)), (17, 1));
        assert!(!is_evening(17) && is_evening(18) && is_evening(1) && !is_evening(5));
    }
}
