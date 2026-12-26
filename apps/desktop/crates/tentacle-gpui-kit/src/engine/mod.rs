//! Le PONT DU MOTEUR — le patron de TOUS les écrans.
//!
//! L'interface n'est qu'une vue : une donnée se DEMANDE au moteur (`tentacle-client` :
//! `client.ask(Intent) → Answer`), jamais par une requête HTTP, jamais par une règle recopiée.
//!
//! ```ignore
//! pub struct LibraryPage { cards: Resource<CardPage> }
//!
//! impl LibraryPage {
//!     pub fn new(id: String, cx: &mut Context<Self>) -> Self {
//!         Self {
//!             // La demande part ; la vue se réveille (`cx.notify()`) quand la réponse arrive ;
//!             // la demande est ANNULÉE si la vue disparaît (la tâche tombe avec elle).
//!             cards: Resource::load(cx, |view| &mut view.cards, move |client| async move {
//!                 ask::library_page_cards(&client, &id).await
//!             }),
//!         }
//!     }
//! }
//! // Au rendu : `match self.cards.state() { Loadable::Loading => …, Ready(page) => …, Failed(why) => … }`
//! ```
//!
//! - `Resource::cached` : la même demande, gardée FRAÎCHE un temps (le `staleTime` du web) ;
//! - `Resource::mirrored` : la même, et au lancement le dernier contenu connu d'un trait (`mirror`, L-7) ;
//! - `Resource::remembered` : montrée telle qu'on l'a laissée (ce que l'écran y a posé compris), et redemandée
//!   derrière à chaque visite ;
//! - `engine::on_event` : un évènement du moteur réveille la vue (abonnement lâché avec elle).

mod cache;
mod flight;
mod mirror;
mod policy;
mod prefetch;
mod resource;

use gpui::{App, AppContext, Context, Entity, EventEmitter, Global, Subscription};
use tentacle_client::{Client, Event};

pub(crate) use cache::change_owner;
pub use cache::{QueryKey, invalidate, invalidate_all, invalidate_named, keep, recall};
pub use mirror::{Mirror, once_known};
pub use prefetch::{prefetch, prefetch_then, shared};
pub use resource::{Loadable, Resource};
pub use tentacle_client::Refused;

/// Le relais des évènements du moteur vers les vues.
pub struct EngineEvents;

impl EventEmitter<Event> for EngineEvents {}

struct Engine {
    client: Client,
    events: Entity<EngineEvents>,
}

impl Global for Engine {}

/// Pose le moteur démarré (par la coquille, une fois) et relaie ses évènements.
pub fn install(client: Client, cx: &mut App) {
    let events = cx.new(|_| EngineEvents);
    let relay = events.downgrade();
    let mut stream = client.events();
    cx.spawn(async move |cx| {
        while let Some(event) = stream.next().await {
            // La session change : son image (`session`) suit AVANT que les vues ne l'apprennent.
            if let Event::Session(tentacle_client::SessionEvent::Changed { session }) = &event {
                let session = session.clone();
                cx.update(|cx| crate::session::set_status(session, cx));
            }
            // Ce que le serveur déclare savoir faire arrive APRÈS la session (sa configuration
            // répond) : l'image des fonctions suit, sinon elle resterait « pas encore établie ».
            if let Event::Capabilities(tentacle_client::CapabilitiesEvent::Changed(view)) = &event {
                let view = view.clone();
                cx.update(|cx| crate::session::set_features(Some(view), cx));
            }
            // Ce qui se périme vieillit au cache AVANT que les pages n'entendent l'évènement qui le cause.
            if let Event::Freshness(event) = &event {
                policy::apply(event);
            }
            if relay.update(cx, |_, cx| cx.emit(event)).is_err() {
                break;
            }
        }
    })
    .detach();
    cache::install();
    policy::install(&client);
    cx.set_global(Engine { client, events });
}

/// Le moteur est-il posé ? (Faux dans un essai de composant sans moteur.)
pub fn is_installed(cx: &App) -> bool {
    cx.has_global::<Engine>()
}

/// La poignée du moteur (toutes les copies désignent le même).
pub fn client(cx: &App) -> Client {
    cx.global::<Engine>().client.clone()
}

/// Un évènement du moteur réveille la vue : garder l'abonnement dans la vue (il tombe avec elle).
pub fn on_event<V: 'static>(
    cx: &mut Context<V>,
    mut handle: impl FnMut(&mut V, &Event, &mut Context<V>) + 'static,
) -> Subscription {
    let events = cx.global::<Engine>().events.clone();
    cx.subscribe(&events, move |view, _, event, cx| handle(view, event, cx))
}
