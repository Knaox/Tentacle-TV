//! Le désabonnement et le service de la plateforme, course par course — sans
//! le cœur : le fil qui parle est tenu à la main, chaque entrelacement est
//! CHOISI, aucun ne dépend du hasard.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use super::{Key, ListenerId, Listeners, Role};

/// Assez pour qu'un fil qui n'attend rien ait fini mille fois.
const LONG_ENOUGH: Duration = Duration::from_millis(150);

/// Un écouteur qui s'arrête DANS l'appel : il dit qu'il y est, puis attend.
struct Held {
    entered: Receiver<()>,
    release: Sender<()>,
    calls: Arc<AtomicUsize>,
}

fn held(listeners: &Listeners, role: Role) -> (ListenerId, Held) {
    let (enter, entered) = channel();
    let (release, released) = channel::<()>();
    let calls = Arc::new(AtomicUsize::new(0));
    let counter = calls.clone();
    let id = listeners.add(
        role,
        None,
        Box::new(move |_| {
            let _ = enter.send(());
            let _ = released.recv();
            counter.fetch_add(1, Ordering::SeqCst);
        }),
    );
    (
        id,
        Held {
            entered,
            release,
            calls,
        },
    )
}

/// Un écouteur qui note ce qu'il reçoit.
fn recording(listeners: &Listeners, role: Role) -> (ListenerId, Arc<Mutex<Vec<String>>>) {
    let seen: Arc<Mutex<Vec<String>>> = Arc::default();
    let sink = seen.clone();
    let id = listeners.add(
        role,
        None,
        Box::new(move |json| sink.lock().unwrap().push(json.to_owned())),
    );
    (id, seen)
}

/// Lance `remove` sur un autre fil ; le canal dit quand il a rendu la main.
fn remove_elsewhere(listeners: &Arc<Listeners>, id: ListenerId) -> Receiver<()> {
    let (done, returned) = channel();
    let listeners = listeners.clone();
    thread::spawn(move || {
        listeners.remove(id);
        let _ = done.send(());
    });
    returned
}

#[test]
fn unsubscribing_waits_for_the_event_in_flight_and_nothing_comes_after() {
    let listeners = Arc::new(Listeners::new());
    let (id, held) = held(&listeners, Role::Events);
    let core = {
        let listeners = listeners.clone();
        thread::spawn(move || listeners.tell("1"))
    };
    held.entered.recv().unwrap();

    // L'évènement est DANS l'écouteur : le désabonnement ne rend pas la main.
    let first = remove_elsewhere(&listeners, id);
    assert_eq!(first.recv_timeout(LONG_ENOUGH), Err(RecvTimeoutError::Timeout));
    // Un second désabonnement du même écouteur attend lui aussi : lui non plus
    // ne doit pas laisser croire que le contexte est libre.
    let second = remove_elsewhere(&listeners, id);
    assert_eq!(second.recv_timeout(LONG_ENOUGH), Err(RecvTimeoutError::Timeout));
    assert_eq!(held.calls.load(Ordering::SeqCst), 0);

    held.release.send(()).unwrap();
    first.recv_timeout(Duration::from_secs(5)).expect("la barrière se lève");
    second.recv_timeout(Duration::from_secs(5)).expect("pour les deux");
    assert_eq!(held.calls.load(Ordering::SeqCst), 1, "l'appel en vol est allé au bout");
    assert!(core.join().unwrap());

    assert!(!listeners.tell("2"), "plus personne n'écoute");
    assert_eq!(held.calls.load(Ordering::SeqCst), 1);
    assert!(listeners.is_empty());
}

#[test]
fn an_event_already_on_its_way_never_reaches_a_listener_removed_before_its_turn() {
    // L'évènement a choisi ses destinataires (A puis B) ; B est ôté pendant qu'il est chez A.
    let listeners = Arc::new(Listeners::new());
    let (_, first) = held(&listeners, Role::Events);
    let (second, seen) = recording(&listeners, Role::Events);
    let core = {
        let listeners = listeners.clone();
        thread::spawn(move || listeners.tell("1"))
    };
    first.entered.recv().unwrap();
    // B n'est pas en cours d'appel : son désabonnement n'attend pas A.
    remove_elsewhere(&listeners, second)
        .recv_timeout(Duration::from_secs(5))
        .expect("se désabonner n'attend que son propre écouteur");
    first.release.send(()).unwrap();
    core.join().unwrap();
    assert!(seen.lock().unwrap().is_empty());
}

#[test]
fn a_listener_may_remove_itself_and_that_call_is_the_last() {
    let listeners = Arc::new(Listeners::new());
    let (calls, own_id) = (Arc::new(AtomicUsize::new(0)), Arc::new(Mutex::new(None)));
    let alive = Arc::new(());
    let id = {
        let (listeners, calls, own_id, alive) = (listeners.clone(), calls.clone(), own_id.clone(), alive.clone());
        listeners.clone().add(
            Role::Events,
            None,
            Box::new(move |_| {
                listeners.remove(own_id.lock().unwrap().expect("posé avant le premier évènement"));
                assert_eq!(
                    Arc::strong_count(&alive),
                    2,
                    "ce qu'il porte vit jusqu'au bout de l'appel"
                );
                calls.fetch_add(1, Ordering::SeqCst);
            }),
        )
    };
    *own_id.lock().unwrap() = Some(id);
    assert!(listeners.tell("1"));
    assert!(!listeners.tell("2"));
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(Arc::strong_count(&alive), 1, "puis il est lâché");
    assert!(listeners.is_empty());
}

#[test]
fn a_platform_request_has_one_recipient_and_the_subscribers_do_not_see_it() {
    let listeners = Listeners::new();
    let (_, app) = recording(&listeners, Role::Events);
    // Sans service : aux abonnés, comme avant (le JavaScript répond).
    assert!(listeners.request("demande 1"));
    let (native, served) = recording(&listeners, Role::HostRequests);
    assert!(listeners.request("demande 2"));
    assert!(listeners.tell("évènement"));
    assert_eq!(*app.lock().unwrap(), ["demande 1", "évènement"]);
    assert_eq!(*served.lock().unwrap(), ["demande 2"]);
    // Le service parti, les abonnés reprennent.
    listeners.remove(native);
    assert!(listeners.request("demande 3"));
    assert_eq!(app.lock().unwrap().last().map(String::as_str), Some("demande 3"));
}

#[test]
fn a_new_service_replaces_the_old_one_and_an_old_goodbye_does_not_undo_it() {
    let listeners = Arc::new(Listeners::new());
    let (old, held) = held(&listeners, Role::HostRequests);
    let core = {
        let listeners = listeners.clone();
        thread::spawn(move || listeners.request("1"))
    };
    held.entered.recv().unwrap();

    let (installed, new) = channel();
    let replacing = {
        let listeners = listeners.clone();
        thread::spawn(move || {
            let recorded = recording(&listeners, Role::HostRequests);
            let _ = installed.send(());
            recorded
        })
    };
    // L'ancien est encore dans son appel : son remplacement, puis son adieu, l'attendent.
    assert_eq!(new.recv_timeout(LONG_ENOUGH), Err(RecvTimeoutError::Timeout));
    let goodbye = remove_elsewhere(&listeners, old);
    assert_eq!(goodbye.recv_timeout(LONG_ENOUGH), Err(RecvTimeoutError::Timeout));
    held.release.send(()).unwrap();
    goodbye.recv_timeout(Duration::from_secs(5)).unwrap();
    let (id, served) = replacing.join().unwrap();
    core.join().unwrap();

    assert!(listeners.request("2"));
    assert_eq!(
        *served.lock().unwrap(),
        ["2"],
        "l'adieu tardif de l'ancien ne touche pas le nouveau"
    );
    listeners.remove(id);
    assert!(listeners.is_empty());
    assert_eq!(held.calls.load(Ordering::SeqCst), 1);
}

#[test]
fn a_request_nobody_can_hear_is_said_unheard() {
    let listeners = Listeners::new();
    assert!(!listeners.request("1"));
    let (id, _) = recording(&listeners, Role::HostRequests);
    assert!(listeners.request("2"));
    assert!(!listeners.tell("un évènement ne va pas au service"));
    listeners.remove(id);
    assert!(!listeners.request("3"));
}

#[test]
fn a_listener_that_panics_does_not_condemn_the_others() {
    let listeners = Arc::new(Listeners::new());
    let broken = listeners.add(
        Role::Events,
        None,
        Box::new(|_| panic!("écouteur cassé (attendu dans cet essai)")),
    );
    let (_, seen) = recording(&listeners, Role::Events);
    let told = {
        let listeners = listeners.clone();
        thread::spawn(move || listeners.tell("1")).join()
    };
    assert!(told.is_err());
    remove_elsewhere(&listeners, broken)
        .recv_timeout(Duration::from_secs(5))
        .expect("son verrou empoisonné se reprend");
    assert!(listeners.tell("2"));
    assert_eq!(*seen.lock().unwrap(), ["2"]);
}

#[test]
fn a_named_listener_is_added_once_and_its_name_removes_every_role_it_took() {
    let listeners = Listeners::new();
    let calls = Arc::new(AtomicUsize::new(0));
    let add = |role, key| {
        let counter = calls.clone();
        listeners.add(
            role,
            Some(key),
            Box::new(move |_| {
                counter.fetch_add(1, Ordering::SeqCst);
            }),
        )
    };
    // Le JavaScript se recharge : le même rappel, le même contexte, deux fois.
    let first = add(Role::Events, Key(1, 1));
    assert_eq!(add(Role::Events, Key(1, 1)), first);
    listeners.tell("1");
    assert_eq!(calls.swap(0, Ordering::SeqCst), 1, "un seul écouteur");
    // Un autre contexte est un autre écouteur ; un autre rôle aussi.
    add(Role::Events, Key(1, 2));
    add(Role::HostRequests, Key(1, 1));
    listeners.tell("2");
    assert_eq!(calls.swap(0, Ordering::SeqCst), 2);

    listeners.remove_key(Key(1, 1));
    listeners.tell("3");
    listeners.request("4");
    assert_eq!(calls.swap(0, Ordering::SeqCst), 2, "il ne reste que (1, 2)");
    // Ôté, le nom est libre : une nouvelle adresse peut être la même.
    assert_ne!(add(Role::Events, Key(1, 1)), first);
}
