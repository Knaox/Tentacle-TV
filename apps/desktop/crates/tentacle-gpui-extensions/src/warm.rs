//! Le PRÉCHARGEMENT : lire une vue d'AVANCE, sans la surveiller, et la garder au cache — le clic
//! qui suit la montre dans son image. Là où le geste suivant est probable : une entrée de navigation, un onglet, une
//! carte où le pointeur s'arrête ; et, une fois l'accueil posé, les pages que la navigation montre.
//!
//! Jamais une rafale : une vue encore fraîche ou déjà demandée ne repart pas ; le pointeur qui TRAVERSE ne demande
//! rien (`HOLD`) ; deux lectures d'avance au plus, la plus ancienne s'arrête pour la suivante.
//!
//! Une autre zone (la barre de Tentacle, le rail d'Octave) préchauffe une page sans dépendre de
//! cette crate, par l'action nommée `extensions::Warm { nav }`.
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use gpui::{Action, App, Task};
use serde::Deserialize;
use tentacle_gpui_kit::{activity, connectivity, engine, first_screen, route};

use crate::ask::{self, ViewAddress};
use crate::seed::Seed;
use crate::{ahead, cache, registry};

/// Une vue plus jeune que cela est encore fraîche : rien ne repart (le moteur la rend telle quelle au clic).
const FRESH: Duration = Duration::from_secs(8);
/// Le pointeur posé depuis ce temps vise la carte ; plus bref, il ne fait que passer. Ses images d'abord (celles que la
/// carte a déjà nommées), puis sa vue : une requête chez l'extension, qui en fait souvent plusieurs chez un service.
const HOLD: Duration = Duration::from_millis(60);
const HOLD_VIEW: Duration = Duration::from_millis(100);
/// Les lectures d'avance en vol, au plus.
const FLYING_MAX: usize = 2;

/// Au lancement : on regarde à ce rythme si l'accueil est posé, on n'attend pas plus longtemps, et le réseau doit s'être
/// tu depuis ce temps.
const LAUNCH_LOOK: Duration = Duration::from_millis(400);
const LAUNCH_LOOKS: usize = 50;
const QUIET_MS: u64 = 700;
/// Autant de pages préparées au lancement, l'une après l'autre.
const LAUNCH_PAGES: usize = 2;

struct Flight {
    key: String,
    /// Lâchée, la lecture s'arrête (sauf si un volet l'attend aussi : le moteur la partage).
    _task: Task<()>,
}

thread_local! {
    static FLYING: RefCell<Vec<Flight>> = const { RefCell::new(Vec::new()) };
    /// Ce que le pointeur vise, le temps de `HOLD` : une seule carte à la fois.
    static AIMED: RefCell<Option<Task<()>>> = const { RefCell::new(None) };
    static LAUNCHED: Cell<bool> = const { Cell::new(false) };
}

/// Préchauffer la page d'une entrée de navigation.
#[derive(Clone, PartialEq, Deserialize, schemars::JsonSchema, Action)]
#[action(namespace = extensions)]
pub struct Warm {
    pub nav: String,
}

pub(crate) fn init(cx: &mut App) {
    cx.on_action(|action: &Warm, cx| {
        if let Some((address, _)) = registry::address_of(&action.nav, cx) {
            warm(address, cx);
        }
    });
}

/// La session change : ce qui était demandé d'avance ne l'est plus.
pub(crate) fn forget() {
    FLYING.with_borrow_mut(Vec::clear);
    AIMED.set(None);
    LAUNCHED.set(false);
}

/// Le pointeur se pose sur ce qui mène à cette vue ; `seed` : ce que sa feuille montrerait dans l'image du clic.
pub fn aim(address: ViewAddress, seed: Option<Seed>, cx: &mut App) {
    AIMED.set(Some(cx.spawn(async move |cx| {
        cx.background_executor().timer(HOLD).await;
        if let Some(seed) = seed {
            cx.update(|cx| ahead::prepare_seed(&seed, cx));
        }
        cx.background_executor().timer(HOLD_VIEW).await;
        cx.update(|cx| warm(address, cx));
    })));
}

/// Lit cette vue d'avance et la garde, ses premières images à la suite. Un refus ne laisse rien.
pub fn warm(address: ViewAddress, cx: &mut App) {
    let key = cache::key(&address);
    let known = |flying: &Vec<Flight>| flying.iter().any(|flight| flight.key == key);
    if !engine::is_installed(cx)
        || connectivity::offline(cx)
        || cache::age(cx, &key).is_some_and(|age| age <= FRESH)
        || FLYING.with_borrow(known)
    {
        return;
    }
    crate::trace::mark("warm", &address.path, "");
    let task = cx.spawn({
        let key = key.clone();
        async move |cx| {
            read(address, cx).await;
            FLYING.with_borrow_mut(|flying| flying.retain(|flight| flight.key != key));
        }
    });
    FLYING.with_borrow_mut(|flying| {
        flying.push(Flight { key, _task: task });
        if flying.len() > FLYING_MAX {
            flying.remove(0);
        }
    });
}

async fn read(address: ViewAddress, cx: &mut gpui::AsyncApp) {
    let client = cx.update(|cx| engine::client(cx));
    let Ok(view) = ask::open(&client, address.clone()).await else {
        return;
    };
    cx.update(|cx| {
        crate::trace::mark("warmed", &address.path, "");
        let view = Rc::new(view);
        cache::write(cx, &address, &view);
        ahead::prepare(&view, cx);
    });
}

/// L'accueil est-il posé, et le réseau tranquille ?
fn settled() -> bool {
    first_screen::is_ready("/") && activity::in_flight() == 0 && activity::idle_ms() >= QUIET_MS
}

/// Une fois par séance, après l'accueil : les pages que la navigation montre, l'une après l'autre.
pub(crate) fn at_launch(cx: &mut App) {
    if LAUNCHED.replace(true) {
        return;
    }
    cx.spawn(async move |cx| {
        for _ in 0..LAUNCH_LOOKS {
            cx.background_executor().timer(LAUNCH_LOOK).await;
            if settled() {
                break;
            }
        }
        let pages = cx.update(|cx| {
            let here = route::current(cx).path;
            if connectivity::offline(cx) || registry::address_of(&here, cx).is_some() {
                return Vec::new();
            }
            registry::front(cx)
        });
        for address in pages.into_iter().take(LAUNCH_PAGES) {
            // Un autre compte a pris la place : ses pages à lui se prépareront.
            if !LAUNCHED.get() {
                return;
            }
            read(address, cx).await;
        }
    })
    .detach();
}
