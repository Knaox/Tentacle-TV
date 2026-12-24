//! La question de l'ouverture (« Qui regarde ? ») pour la session EN COURS : l'état du processus.
//! Le moteur dit pour quelle session elle se pose et où lire sa réponse (`opening_question`), et ce
//! que vaut la réponse fraîche du serveur quand l'app s'est ouverte d'après le miroir
//! (`late_answer_asks`) ; ce module retient et applique — ni règle, ni durée à lui.
//!
//! K-17 : une famille créée par l'administrateur se voit dès l'ouverture SUIVANTE — après une
//! connexion (la question se lit au serveur), ou au lancement même si le miroir date d'avant
//! elle (l'app s'ouvre, la réponse du serveur la couvre dans l'attente bornée).
use std::cell::RefCell;
use std::time::{Duration, Instant};

use gpui::App;
use tentacle_client::{
    LAUNCH_CHECK_BUDGET_MS, OpeningQuestion, SessionMode, SessionOrigin, late_answer_asks, opening_question,
};
use tentacle_gpui_kit::session::SessionStatus;
use tentacle_gpui_kit::{engine, route};

use super::model::Listing;
use super::ops::{self, Mode};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Seen {
    Unknown,
    Out,
    In,
}

struct Opening {
    /// La question en attente pour la session posée ; `None` : elle a sa réponse.
    question: OpeningQuestion,
    seen: Seen,
    /// L'app ouverte d'après le miroir, à cet instant : le serveur peut encore imposer la question.
    late_since: Option<Instant>,
    /// La liste fraîche qui l'impose, lue par l'écran à son arrivée.
    fresh: Option<Listing>,
    /// Où l'on allait quand la question s'est posée.
    return_to: Option<String>,
}

thread_local! {
    static OPENING: RefCell<Opening> = const {
        RefCell::new(Opening {
            // La première session du processus est celle relue du lancement précédent.
            question: OpeningQuestion::MirrorFirst,
            seen: Seen::Unknown,
            late_since: None,
            fresh: None,
            return_to: None,
        })
    };
}

fn with<T>(change: impl FnOnce(&mut Opening) -> T) -> T {
    OPENING.with(|opening| change(&mut opening.borrow_mut()))
}

/// La session change d'état (la garde des routes le dit AVANT de décider) : une session qui
/// paraît après une déconnexion a été ouverte ICI, par une connexion — peu importe laquelle
/// (mot de passe, connexion rapide, inscription), et que le moteur l'ait dit avant l'écran.
pub fn track(status: &SessionStatus) {
    let now = match status {
        SessionStatus::Unknown => Seen::Unknown,
        SessionStatus::SignedOut => Seen::Out,
        SessionStatus::SignedIn(_) => Seen::In,
    };
    with(|opening| {
        if let (Seen::Out, SessionStatus::SignedIn(view)) = (opening.seen, status) {
            opening.question = opening_question(SessionOrigin::SignedIn, view.mode == SessionMode::Server);
        }
        if now == Seen::Out {
            // La session est partie : la réponse tardive n'a plus d'objet.
            opening.late_since = None;
            opening.fresh = None;
        }
        opening.seen = now;
    });
}

/// Un profil vient d'être choisi ici (ou l'app continue hors ligne) : la question a sa réponse.
pub fn settle() {
    with(|opening| {
        opening.question = opening_question(SessionOrigin::ProfilePicked, true);
        opening.late_since = None;
        opening.fresh = None;
    });
}

/// La question en attente, prise une fois.
pub fn take_question() -> OpeningQuestion {
    with(|opening| std::mem::replace(&mut opening.question, OpeningQuestion::None))
}

pub fn keep_return(address: String) {
    with(|opening| opening.return_to = Some(address));
}

/// Là où mener après l'écran (l'adresse d'avant la question, sinon l'accueil).
pub fn return_address() -> String {
    with(|opening| opening.return_to.take()).unwrap_or_else(|| "/".to_owned())
}

/// La liste fraîche qui a imposé la question, pour l'écran qui arrive.
pub fn take_fresh() -> Option<Listing> {
    with(|opening| opening.fresh.take())
}

/// « Qui regarde ? » peut encore s'imposer : les fenêtres du démarrage attendent.
pub fn pending() -> bool {
    with(|opening| opening.late_since.is_some())
}

/// L'attente se clôt (réponse reçue ou délai passé) : ce qui attendait se repose la question.
fn close(since: Instant, cx: &mut App) {
    let closed = with(|opening| {
        let ours = opening.late_since == Some(since);
        if ours {
            opening.late_since = None;
        }
        ours
    });
    if closed {
        crate::whats_new::consider(cx);
    }
}

/// L'app s'ouvre d'après le MIROIR, sans la question : la réponse du serveur est attendue en
/// fond, et l'impose encore si elle arrive dans l'attente bornée (une famille née depuis).
pub fn watch_late(mode: Mode, cx: &mut App) {
    if mode != Mode::Server {
        return;
    }
    let since = Instant::now();
    with(|opening| opening.late_since = Some(since));
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let fresh = ops::listing(client, mode).await.map(Listing::at_launch);
        cx.update(|cx| {
            super::refusal::heard(fresh.as_ref().err(), cx);
            let elapsed = i64::try_from(since.elapsed().as_millis()).unwrap_or(i64::MAX);
            let settled = with(|opening| opening.late_since != Some(since));
            let asks = fresh.as_ref().is_ok_and(|fresh| fresh.wanted_at_launch);
            if late_answer_asks(asks, elapsed, settled)
                && let Ok(fresh) = fresh
            {
                let current = route::current(cx);
                with(|opening| {
                    opening.fresh = Some(fresh);
                    opening.return_to = Some(current.address());
                });
                route::replace(super::AT_LATE, cx);
            }
            close(since, cx);
        });
    })
    .detach();
    cx.spawn(async move |cx| {
        let budget = Duration::from_millis(u64::try_from(LAUNCH_CHECK_BUDGET_MS).unwrap_or_default());
        cx.background_executor().timer(budget).await;
        cx.update(|cx| close(since, cx));
    })
    .detach();
}
