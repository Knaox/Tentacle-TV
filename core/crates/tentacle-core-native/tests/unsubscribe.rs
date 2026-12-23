//! Le désabonnement par la porte C, sous le feu : le vrai fil du cœur parle
//! sans arrêt pendant que des hôtes s'abonnent, se désabonnent et LIBÈRENT leur
//! contexte. Les entrelacements choisis un par un sont dans `src/listeners/tests.rs` ;
//! ici, c'est le nombre, et le vrai chemin (`tentacle_core.h`).
//!
//! La moitié des contextes n'est que MARQUÉE libérée (un appel tardif se voit,
//! sans comportement indéfini) ; l'autre est vraiment rendue à l'allocateur, pour
//! qu'AddressSanitizer la surveille :
//!   RUSTFLAGS=-Zsanitizer=address cargo +nightly test -p tentacle-core-native \
//!     --target aarch64-apple-darwin --test unsubscribe

use std::ffi::{CStr, CString, c_char, c_void};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use tentacle_core_native::ffi::{
    tentacle_core_dispatch, tentacle_core_start, tentacle_core_subscribe, tentacle_core_unsubscribe,
};

const FIRE: Duration = Duration::from_secs(3);
const HOSTS: usize = 4;

static LATE_CALLS: AtomicUsize = AtomicUsize::new(0);
static CALLS: AtomicUsize = AtomicUsize::new(0);
static STOP: AtomicBool = AtomicBool::new(false);

/// Le contexte d'un hôte : ce qu'un rappel touche.
struct HostContext {
    freed: AtomicBool,
    inside: AtomicBool,
}

/// Un évènement : il touche le contexte en entrant et en sortant, avec un peu de travail entre les deux.
unsafe extern "C" fn touch(context: *mut c_void, _message: *const c_char, _length: usize) {
    // SAFETY : c'est ce que l'essai vérifie — le contexte vit tant que `unsubscribe` n'a pas rendu la main.
    let context = unsafe { &*context.cast::<HostContext>() };
    let late_before = context.freed.load(Ordering::SeqCst);
    context.inside.store(true, Ordering::SeqCst);
    let until = Instant::now() + Duration::from_micros(20);
    while Instant::now() < until {
        std::hint::spin_loop();
    }
    context.inside.store(false, Ordering::SeqCst);
    if late_before || context.freed.load(Ordering::SeqCst) {
        LATE_CALLS.fetch_add(1, Ordering::SeqCst);
    }
    CALLS.fetch_add(1, Ordering::Relaxed);
}

unsafe extern "C" fn ignore(_context: *mut c_void, _message: *const c_char, _length: usize) {}

/// L'app : elle répond aux demandes du cœur, depuis le rappel (l'envoi ne fait que déposer).
unsafe extern "C" fn answer_the_platform(_context: *mut c_void, message: *const c_char, _length: usize) {
    // SAFETY : un texte terminé par un zéro, valable pendant l'appel.
    let event: Value = serde_json::from_str(unsafe { CStr::from_ptr(message) }.to_str().unwrap()).unwrap();
    if event["domain"] != "host" {
        return;
    }
    let result = match event["request"]["kind"].as_str() {
        Some("storageGet" | "vaultGet") => json!({ "kind": "value", "value": "42" }),
        Some("storageSet" | "storageRemove") => json!({ "kind": "done" }),
        _ => json!({ "kind": "failed", "code": "unsupported" }),
    };
    send(
        &json!({ "domain": "host", "type": "response", "id": event["id"], "result": result }),
        ignore,
    );
}

fn send(intent: &Value, reply: unsafe extern "C" fn(*mut c_void, *const c_char, usize)) {
    let intent = CString::new(intent.to_string()).unwrap();
    // SAFETY : `intent` est un texte C ; le rappel ne lit pas son contexte.
    unsafe { tentacle_core_dispatch(intent.as_ptr(), reply, std::ptr::null_mut()) };
}

/// Entretient le feu : chaque réponse relance une intention, qui fait plusieurs évènements.
unsafe extern "C" fn keep_firing(_context: *mut c_void, _message: *const c_char, _length: usize) {
    if !STOP.load(Ordering::SeqCst) {
        fire();
    }
}

fn fire() {
    send(
        &json!({ "domain": "probe", "type": "platform", "key": "tentacle_probe", "value": "42" }),
        keep_firing,
    );
}

/// Un hôte s'abonne, laisse passer quelques évènements, se désabonne, libère. Rend le nombre de
/// tours et combien de désabonnements sont tombés PENDANT un appel (la course visée).
fn come_and_go(really_free: bool, until: Instant) -> (usize, usize) {
    let mut kept: Vec<Box<HostContext>> = Vec::new();
    let (mut rounds, mut caught_inside) = (0, 0);
    while Instant::now() < until {
        let context = Box::new(HostContext {
            freed: AtomicBool::new(false),
            inside: AtomicBool::new(false),
        });
        let raw: *mut c_void = std::ptr::from_ref(&*context).cast_mut().cast();
        // SAFETY : `context` vit jusqu'après `tentacle_core_unsubscribe`.
        unsafe { tentacle_core_subscribe(touch, raw) };
        // Une fois sur deux, on attend d'être DANS un appel pour se désabonner.
        let patience = Instant::now() + Duration::from_micros(400);
        while rounds % 2 == 0 && Instant::now() < patience && !context.inside.load(Ordering::SeqCst) {
            std::hint::spin_loop();
        }
        caught_inside += usize::from(context.inside.load(Ordering::SeqCst));
        // SAFETY : la paire donnée plus haut ; aucun verrou n'est tenu.
        unsafe { tentacle_core_unsubscribe(touch, raw) };
        context.freed.store(true, Ordering::SeqCst);
        if really_free {
            drop(context);
        } else {
            kept.push(context);
        }
        rounds += 1;
    }
    // Un appel tardif aurait encore le temps de se montrer avant la fin des contextes gardés.
    thread::sleep(Duration::from_millis(100));
    (rounds, caught_inside)
}

// Un seul essai : le cœur est une instance par processus.
#[test]
fn no_event_ever_touches_a_context_freed_after_unsubscribing() {
    let null = std::ptr::null_mut();
    // SAFETY : des textes C et des rappels sans contexte.
    unsafe {
        // Avant le démarrage, et deux fois (le JavaScript se recharge) : un seul écouteur.
        tentacle_core_subscribe(answer_the_platform, null);
        tentacle_core_subscribe(answer_the_platform, null);
        assert_eq!(tentacle_core_start(c"{}".as_ptr()), 0);
    }
    for _ in 0..4 {
        fire();
    }
    let until = Instant::now() + FIRE;
    let hosts: Vec<_> = (0..HOSTS)
        .map(|host| thread::spawn(move || come_and_go(host % 2 == 0, until)))
        .collect();
    let (rounds, caught_inside) = hosts
        .into_iter()
        .map(|host| host.join().unwrap())
        .fold((0, 0), |sum, one| (sum.0 + one.0, sum.1 + one.1));
    STOP.store(true, Ordering::SeqCst);

    let (calls, late) = (CALLS.load(Ordering::SeqCst), LATE_CALLS.load(Ordering::SeqCst));
    println!("{rounds} abonnements, {calls} appels, {caught_inside} désabonnements en plein appel, {late} tardifs");
    assert_eq!(late, 0, "un évènement a touché un contexte libéré");
    // L'essai ne vaut que s'il a vraiment joué la course.
    assert!(calls > 100, "trop peu d'évènements : {calls}");
    assert!(
        caught_inside > 20,
        "trop peu de désabonnements en plein appel : {caught_inside}"
    );
}
