//! Le tableau et la fiche se tiennent à jour SANS recharger (`useNotificationsLive`,
//! `useUpdateTicketStatus.onSettled`) : un geste fait ici (statut, réponse, suppression) prévient
//! les autres vues des tickets ; un `notifications:update` du serveur (un ticket a bougé ailleurs :
//! l'auteur l'a fermé, y a répondu) arrive par le moteur comme la rangée `notifications`.
use gpui::{App, AppContext, Context, Entity, EventEmitter, Global, Subscription};
use tentacle_client::{Event, LibraryEvent};
use tentacle_gpui_kit::engine;

/// Un ticket a changé (ici ou sur le serveur) : les vues des tickets relisent.
pub struct TicketsChanged;

struct Bus;

impl EventEmitter<TicketsChanged> for Bus {}

struct LiveBus(Entity<Bus>);

impl Global for LiveBus {}

fn bus(cx: &mut App) -> Entity<Bus> {
    if !cx.has_global::<LiveBus>() {
        let bus = cx.new(|_| Bus);
        cx.set_global(LiveBus(bus));
    }
    cx.global::<LiveBus>().0.clone()
}

/// Un geste vient de changer un ticket : les autres vues relisent.
pub fn changed(cx: &mut App) {
    bus(cx).update(cx, |_, cx| cx.emit(TicketsChanged));
}

/// La vue relit à chaque changement (geste ici, ou ticket qui a bougé sur le serveur). Les
/// abonnements tombent avec la vue.
pub fn observe<V: 'static>(cx: &mut Context<V>, reload: fn(&mut V, &mut Context<V>)) -> Vec<Subscription> {
    let bus = bus(cx);
    let mut subscriptions = vec![cx.subscribe(&bus, move |view, _, _: &TicketsChanged, cx| reload(view, cx))];
    if engine::is_installed(cx) {
        subscriptions.push(engine::on_event(cx, move |view, event, cx| {
            if is_ticket_news(event) {
                reload(view, cx);
            }
        }));
    }
    subscriptions
}

/// Ce que le web invalide sur `notifications:update` (`NOTIFICATION_LIVE_KEYS`) : la rangée
/// `notifications`, ou une clé `tickets` / `ticket`.
fn is_ticket_news(event: &Event) -> bool {
    let Event::Library(LibraryEvent::HomeUpdate {
        carousels, query_keys, ..
    }) = event
    else {
        return false;
    };
    carousels.iter().any(|name| name == "notifications")
        || query_keys
            .iter()
            .any(|key| key.first().is_some_and(|head| head == "tickets" || head == "ticket"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn update(carousels: &[&str], keys: &[&str]) -> Event {
        Event::Library(LibraryEvent::HomeUpdate {
            user_id: None,
            carousels: carousels.iter().map(|name| (*name).to_owned()).collect(),
            query_keys: keys.iter().map(|key| vec![(*key).to_owned()]).collect(),
        })
    }

    #[test]
    fn une_notification_fraiche_fait_relire_les_tickets() {
        assert!(is_ticket_news(&update(&["notifications"], &["notifications"])));
        assert!(is_ticket_news(&update(&[], &["tickets"])));
        assert!(!is_ticket_news(&update(&["recently_added"], &["latest-items"])));
    }
}
