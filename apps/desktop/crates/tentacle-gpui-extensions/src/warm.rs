//! Le PRÉCHARGEMENT : lire une vue d'AVANCE, sans la surveiller, et la garder au cache — le clic
//! qui suit la montre dans son image. Là où le geste suivant est probable : un onglet survolé, une
//! entrée de navigation survolée. Jamais une rafale : une vue encore fraîche ou déjà demandée ne
//! repart pas.
//!
//! Une autre zone (la barre de Tentacle, le rail d'Octave) préchauffe une page sans dépendre de
//! cette crate, par l'action nommée `extensions::Warm { nav }`.
use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;
use std::time::Duration;

use gpui::{Action, App};
use serde::Deserialize;
use tentacle_gpui_kit::engine;

use crate::ask::{self, ViewAddress};
use crate::{cache, registry};

/// Une vue plus jeune que cela est encore fraîche : rien ne repart.
const FRESH: Duration = Duration::from_secs(8);

thread_local! {
    /// Les préchargements en vol (un seul par vue).
    static FLYING: RefCell<HashSet<String>> = RefCell::new(HashSet::new());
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

/// Lit cette vue d'avance et la garde. Un refus ne laisse rien.
pub fn warm(address: ViewAddress, cx: &mut App) {
    let key = cache::key(&address);
    if !engine::is_installed(cx)
        || cache::read(cx, &key).is_some_and(|(_, age)| age <= FRESH)
        || !FLYING.with_borrow_mut(|flying| flying.insert(key.clone()))
    {
        return;
    }
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let answer = ask::open(&client, address.clone()).await;
        cx.update(|cx| {
            if let Ok(view) = answer {
                cache::write(cx, &address, &Rc::new(view));
            }
        });
        FLYING.with_borrow_mut(|flying| flying.remove(&key));
    })
    .detach();
}
