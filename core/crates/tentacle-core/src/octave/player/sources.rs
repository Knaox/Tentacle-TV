//! Le cache des SOURCES de lecture — `octave/sourceCache.ts` : la source
//! prête tout de suite (la copie gardée d'abord), sinon demandée une fois
//! (deux demandes du même titre attendent la même réponse), avec ce que
//! l'extension en a dit : « réessaie plus tard », ou un refus.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use serde_json::Value;

use crate::context::CoreContext;
use crate::host::sync::{SlotSender, slot};
use crate::octave::extension::{music_extension, requests};
use crate::octave::net::{self, MusicCall};
use crate::octave::state::OctaveState;
use crate::octave::track::Track;

/// Une source qui expire dans moins que cela ne se sert plus.
const EXPIRY_MARGIN_MS: f64 = 10_000.0;

type Waiters = Rc<RefCell<Vec<SlotSender<Option<Value>>>>>;

struct InFlight {
    intent: &'static str,
    id: u64,
    waiters: Waiters,
}

#[derive(Default)]
pub struct SourceBook {
    sources: HashMap<String, Value>,
    in_flight: HashMap<String, InFlight>,
    next_request: u64,
    /// Le dernier « réessaie plus tard » de l'extension, par titre.
    retry_hints: HashMap<String, f64>,
    /// Le dernier refus de la source, par titre.
    refusals: HashMap<String, String>,
    /// Les copies complètes gardées sur cet appareil, par clé de titre.
    kept: HashMap<String, Value>,
    /// Celles que le lecteur n'a pas su ouvrir : le serveur, tant que la copie n'a pas changé.
    broken: HashSet<String>,
    /// Les flux DIRECTS que le lecteur du téléphone tient (résolus par lui, sans le serveur), par clé de titre : leur adresse.
    direct: HashMap<String, String>,
    /// Ceux qu'il n'a pas su lire : le serveur, tant que la source ne donne pas une autre adresse.
    refused_direct: HashMap<String, String>,
    /// Change avec le compte : une réponse demandée par le précédent n'entre pas.
    account: u64,
    /// Le banc de trace tient la place des résolveurs (`probe.rs`).
    #[cfg(test)]
    pub probe: Option<Rc<super::probe::Probe>>,
}

impl SourceBook {
    /// La source prête, tout de suite — ou `None`. La copie gardée d'abord.
    pub fn peek(&mut self, track_key: &str, now_ms: f64) -> Option<Value> {
        if let Some(kept) = self.kept.get(track_key).filter(|_| !self.broken.contains(track_key)) {
            return Some(kept.clone());
        }
        let source = self.sources.get(track_key)?;
        let expired = source
            .get("expiresAt")
            .and_then(Value::as_f64)
            .is_some_and(|at| at - EXPIRY_MARGIN_MS <= now_ms);
        if expired {
            self.sources.remove(track_key);
            return None;
        }
        Some(source.clone())
    }

    pub fn put(&mut self, track_key: &str, source: Value) {
        self.sources.insert(track_key.to_owned(), source);
    }

    pub fn invalidate(&mut self, track_key: &str) {
        self.sources.remove(track_key);
    }

    /// Les copies gardées sur l'appareil (la recherche de copie de l'application).
    pub fn set_kept(&mut self, kept: HashMap<String, Value>) {
        self.broken.retain(|key| self.kept.get(key) == kept.get(key));
        self.kept = kept;
    }

    /// Le lecteur n'a pas su ouvrir cette copie.
    pub fn kept_broken(&mut self, track_key: &str) {
        self.broken.insert(track_key.to_owned());
    }

    pub fn is_broken(&self, track_key: &str) -> bool {
        self.broken.contains(track_key)
    }

    /// Ce titre part au lecteur : par ce flux direct, ou par le serveur (`None`).
    pub fn note_direct(&mut self, track_key: &str, url: Option<&str>) {
        match url {
            Some(url) => self.direct.insert(track_key.to_owned(), url.to_owned()),
            None => self.direct.remove(track_key),
        };
    }

    /// Le lecteur n'a pas su lire ce titre : si c'était son flux direct, il ne le sera plus. Faux : c'était le serveur.
    pub fn refuse_direct(&mut self, track_key: &str) -> bool {
        match self.direct.remove(track_key) {
            Some(url) => {
                self.refused_direct.insert(track_key.to_owned(), url);
                true
            }
            None => false,
        }
    }

    pub fn direct_refused(&self, track_key: &str, url: &str) -> bool {
        self.refused_direct.get(track_key).is_some_and(|refused| refused == url)
    }

    /// Un autre compte : ses sources, ses copies gardées et ses refus sont à lui.
    pub fn forget_account(&mut self) {
        self.sources.clear();
        self.in_flight.clear();
        self.retry_hints.clear();
        self.refusals.clear();
        self.kept.clear();
        self.broken.clear();
        self.direct.clear();
        self.refused_direct.clear();
        self.account += 1;
    }

    /// Le refus de la source pour ce titre, une seule fois.
    pub fn take_refusal(&mut self, track_key: &str) -> Option<String> {
        self.refusals.remove(track_key)
    }

    /// Le délai demandé par l'extension pour ce titre, une seule fois.
    pub fn take_retry_hint(&mut self, track_key: &str) -> Option<f64> {
        self.retry_hints.remove(track_key)
    }
}

/// Ce qu'un résolveur rend.
pub enum Resolved {
    Source(Value),
    /// L'extension a dit « réessaie plus tard ».
    Retry(f64),
    /// La source a refusé le titre : le mot dit à l'utilisateur.
    Refused(String),
    None,
}

/// Un titre de la bibliothèque : la source du réseau d'Octave (les deux modes).
async fn resolve_library(context: &CoreContext, jellyfin_id: &str) -> Resolved {
    match net::run(
        context,
        MusicCall::Source {
            id: jellyfin_id.to_owned(),
        },
    )
    .await
    {
        Ok(source) if source.is_object() => Resolved::Source(source),
        _ => Resolved::None,
    }
}

/// Un titre d'EXTENSION : sa source vient de l'extension qui l'a rendu
/// (`music.resolve` du contrat, `extension/requests.rs`) — si c'est bien elle
/// qui sert la musique de cette session.
async fn resolve_external(context: &CoreContext, track: &Track, intent: &'static str) -> Resolved {
    let Some(provider) = music_extension(context).await else {
        return Resolved::None;
    };
    let external = track.field("external");
    let plugin_id = external.and_then(|external| external["pluginId"].as_str());
    match external.and_then(|external| external["id"].as_str()) {
        Some(id) if provider.owns(plugin_id) => requests::resolve_source(context, &provider, id, intent).await,
        _ => Resolved::None,
    }
}

async fn resolve(context: &CoreContext, track: &Track, intent: &'static str) -> Resolved {
    let jellyfin_id = track.text("jellyfinId").filter(|id| !id.is_empty());
    let library = match jellyfin_id {
        Some(id) if track.text("availability") == Some("library") => Some(id),
        _ if track.truthy("external") => None,
        Some(id) => Some(id),
        None => return Resolved::None,
    };
    #[cfg(test)]
    {
        let probe = context.read_state(|octave: &OctaveState| octave.player.sources.probe.clone());
        if let Some(probe) = probe {
            let label = library.map_or_else(|| format!("ext:{}:{intent}", track.key()), |id| format!("lib:{id}"));
            return probe.ask(label, track.key()).await;
        }
    }
    match library {
        Some(id) => resolve_library(context, id).await,
        None => resolve_external(context, track, intent).await,
    }
}

enum Plan {
    Ready(Option<Value>),
    Join(crate::host::sync::SlotReceiver<Option<Value>>),
    Ask(u64, u64, Waiters),
}

/// La source d'un titre : prête, ou demandée — une seule demande par titre.
pub async fn get_source(context: &CoreContext, track: &Track, intent: &'static str) -> Option<Value> {
    let key = track.key().to_owned();
    let now = context.now_ms() as f64;
    let plan = context.with_state(|octave: &mut OctaveState| {
        let book = &mut octave.player.sources;
        if let Some(ready) = book.peek(&key, now) {
            return Plan::Ready(Some(ready));
        }
        // Un clic sur un titre qu'on préchargeait : redemandé comme geste.
        if let Some(pending) = book
            .in_flight
            .get(&key)
            .filter(|pending| intent == "next" || pending.intent != "next")
        {
            let (sender, receiver) = slot();
            pending.waiters.borrow_mut().push(sender);
            return Plan::Join(receiver);
        }
        // Une nouvelle demande : un ancien « réessaie plus tard » ne vaut plus.
        book.retry_hints.remove(&key);
        book.next_request += 1;
        let waiters: Waiters = Rc::default();
        let flight = InFlight {
            intent,
            id: book.next_request,
            waiters: waiters.clone(),
        };
        book.in_flight.insert(key.clone(), flight);
        Plan::Ask(book.next_request, book.account, waiters)
    });
    let (id, account, waiters) = match plan {
        Plan::Ready(source) => return source,
        Plan::Join(receiver) => return receiver.await.flatten(),
        Plan::Ask(id, account, waiters) => (id, account, waiters),
    };
    let resolved = resolve(context, track, intent).await;
    let source = context.with_state(|octave: &mut OctaveState| {
        let book = &mut octave.player.sources;
        if book.account != account {
            return None;
        }
        let source = match resolved {
            Resolved::Retry(after_ms) => {
                book.retry_hints.insert(key.clone(), after_ms);
                None
            }
            Resolved::Refused(reason) => {
                book.refusals.insert(key.clone(), reason);
                None
            }
            Resolved::Source(source) => {
                book.sources.insert(key.clone(), source.clone());
                Some(source)
            }
            Resolved::None => None,
        };
        if book.in_flight.get(&key).is_some_and(|pending| pending.id == id) {
            book.in_flight.remove(&key);
        }
        source
    });
    for waiter in waiters.borrow_mut().drain(..) {
        waiter.fill(source.clone());
    }
    source
}
