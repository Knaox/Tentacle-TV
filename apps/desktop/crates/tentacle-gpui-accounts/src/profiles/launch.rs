//! La question de l'ouverture (« Qui regarde ? »), côté écran. LE MOTEUR la tient (`family/who`) : pour
//! quelle session elle se pose, une fois par lancement, d'après l'appareil d'abord, le serveur ensuite.
//! Ce module retient ce qui n'est qu'à l'app : où l'on allait, la liste qui vient d'imposer l'écran, et
//! l'attente bornée de la réponse du serveur, que les fenêtres du démarrage respectent.
//!
//! K-17 : une famille créée par l'administrateur se voit dès l'ouverture SUIVANTE — après une
//! connexion (la question se lit au serveur), ou au lancement même si le miroir date d'avant
//! elle (l'app s'ouvre, la réponse du serveur la couvre dans l'attente bornée).
use std::cell::RefCell;
use std::time::{Duration, Instant};

use gpui::App;
use tentacle_client::{FamilyWhoIntent, LAUNCH_CHECK_BUDGET_MS};
use tentacle_gpui_kit::{engine, route};

use super::model::{Listing, listing_of};
use super::ops;

struct Opening {
    /// L'app ouverte d'après l'appareil, à cet instant : le serveur peut encore imposer la question.
    late_since: Option<Instant>,
    /// La liste qui impose l'écran, lue à son arrivée.
    fresh: Option<Listing>,
    /// Où l'on allait quand la question s'est posée.
    return_to: Option<String>,
}

thread_local! {
    static OPENING: RefCell<Opening> = const {
        RefCell::new(Opening { late_since: None, fresh: None, return_to: None })
    };
}

fn with<T>(change: impl FnOnce(&mut Opening) -> T) -> T {
    OPENING.with(|opening| change(&mut opening.borrow_mut()))
}

/// La session est partie, ou un profil vient d'être choisi : la réponse tardive n'a plus d'objet.
pub fn forget() {
    with(|opening| {
        opening.late_since = None;
        opening.fresh = None;
    });
}

/// L'app continue sans choisir (« Continuer hors ligne ») : la question a sa réponse, au moteur aussi.
pub fn settle(cx: &App) {
    forget();
    let client = engine::client(cx);
    cx.spawn(async move |_| {
        let _ = ops::who(&client, FamilyWhoIntent::WhoSettle).await;
    })
    .detach();
}

pub fn keep_return(address: String) {
    with(|opening| opening.return_to = Some(address));
}

/// Là où mener après l'écran (l'adresse d'avant la question, sinon l'accueil).
pub fn return_address() -> String {
    with(|opening| opening.return_to.take()).unwrap_or_else(|| "/".to_owned())
}

/// La liste qui a imposé la question, pour l'écran qui arrive.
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

/// L'app s'ouvre d'après ce que l'appareil gardait, sans la question : le serveur est redemandé en
/// fond ; le moteur dit s'il l'impose encore (une famille née depuis), dans l'attente bornée.
pub fn watch_late(cx: &mut App) {
    let since = Instant::now();
    with(|opening| opening.late_since = Some(since));
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let answer = ops::fresh(&client).await;
        cx.update(|cx| {
            let waited = with(|opening| opening.late_since == Some(since));
            if let Ok(answer) = answer
                && answer.imposes
                && waited
            {
                let current = route::current(cx);
                with(|opening| {
                    opening.fresh = Some(listing_of(&answer.board));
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
