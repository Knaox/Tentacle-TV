//! Le profil d'énergie TENU par D-Bus (`HoldProfile`), sur un fil à lui : l'app n'attend jamais le bus — `tuned-ppd` met
//! parfois plus d'une seconde à changer de profil. Le fil ne naît que si l'app a quelque chose à demander, ou si la ligne
//! des Réglages se montre.
use std::cell::OnceCell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};

use gpui::App;
use smol::channel::{Receiver, Sender};
use smol::stream::StreamExt as _;
use tentacle_gpui_kit::t;
use zbus::proxy::{Builder, CacheProperties};
use zbus::zvariant::{OwnedValue, Value};
use zbus::{Connection, Proxy};

use super::ledger::{Ledger, Seen, Step};
use super::rule::Ask;
use crate::calm::{self, Source};

/// Le nom d'aujourd'hui, puis celui d'avant (`tuned-ppd` sert les deux).
const SERVICES: [(&str, &str); 2] = [
    (
        "org.freedesktop.UPower.PowerProfiles",
        "/org/freedesktop/UPower/PowerProfiles",
    ),
    ("net.hadess.PowerProfiles", "/net/hadess/PowerProfiles"),
];
const PERFORMANCE: &str = "performance";
/// Qui le tient, pour le menu d'énergie du bureau : le nom de notre `.desktop` (`linux/tree.sh`).
const APP: &str = "tentacle-tv";

/// Des profils ou des prises, tels que le service les rend.
type Entries = Vec<HashMap<String, OwnedValue>>;

/// 0 : pas encore demandé ; 1 : offert ; 2 : non.
static OFFERED: AtomicU8 = AtomicU8::new(0);

thread_local! {
    static LINE: OnceCell<Line> = const { OnceCell::new() };
}

/// Un mot de l'app.
#[derive(Clone, Copy, Debug)]
pub(super) struct Word {
    pub ask: Ask,
    /// Le réglage vient de changer.
    pub chosen: bool,
}

/// Le fil : ce que l'app veut, et la réponse à « offert ? ».
struct Line {
    words: Sender<Word>,
    known: Receiver<()>,
}

fn with_line<R>(f: impl FnOnce(&Line) -> R) -> R {
    LINE.with(|line| {
        f(line.get_or_init(|| {
            let (words, heard) = smol::channel::unbounded();
            let (know, known) = smol::channel::bounded(1);
            let spawned = std::thread::Builder::new().name("power".into()).spawn(move || {
                zbus::block_on(async {
                    if let Err(err) = serve(&heard, &know).await {
                        log::info!("profil d'énergie : {err}");
                    }
                    let _ = OFFERED.compare_exchange(0, 2, Ordering::Relaxed, Ordering::Relaxed);
                    let _ = know.try_send(());
                });
            });
            if spawned.is_err() {
                OFFERED.store(2, Ordering::Relaxed);
            }
            Line { words, known }
        }))
    })
}

/// Tant que l'app n'a rien demandé, aucun fil.
pub(super) fn tell(word: Word) {
    let asleep = LINE.with(|line| line.get().is_none());
    if word.ask != Ask::Rest || !asleep {
        with_line(|line| {
            let _ = line.words.try_send(word);
        });
    }
}

/// Le service offre-t-il ce profil ? Pas encore su quand la ligne se dessine : elle paraît à la réponse.
pub(super) fn offered(cx: &mut App) -> bool {
    match OFFERED.load(Ordering::Relaxed) {
        1 => return true,
        2 => return false,
        _ => {}
    }
    let known = with_line(|line| line.known.clone());
    cx.spawn(async move |cx| {
        if known.recv().await.is_ok() {
            cx.update(|cx| cx.refresh_windows());
        }
    })
    .detach();
    false
}

/// Le service qui offre le profil, sinon rien.
async fn service(bus: &Connection) -> Option<Proxy<'static>> {
    for (name, path) in SERVICES {
        let proxy: zbus::Result<Proxy<'static>> = async {
            Builder::new(bus)
                .destination(name)?
                .path(path)?
                .interface(name)?
                .cache_properties(CacheProperties::No)
                .build()
                .await
        }
        .await;
        let Ok(proxy) = proxy else { continue };
        if proxy
            .get_property::<Entries>("Profiles")
            .await
            .is_ok_and(|all| offers(&all))
        {
            return Some(proxy);
        }
    }
    None
}

/// PUR : « performance » est-il au nombre des profils ? Un PC qui chauffe ou un portable bridé peut ne pas l'avoir.
fn offers(profiles: &[HashMap<String, OwnedValue>]) -> bool {
    profiles
        .iter()
        .filter_map(|profile| profile.get("Profile"))
        .any(|name| matches!(&**name, Value::Str(name) if name.as_str() == PERFORMANCE))
}

async fn look(service: &Proxy<'_>) -> Seen {
    let holds = service.get_property::<Entries>("ActiveProfileHolds").await;
    Seen {
        active: service.get_property("ActiveProfile").await.unwrap_or_default(),
        borrowed: holds.is_ok_and(|holds| !holds.is_empty()),
    }
}

enum Event {
    Word(Word),
    /// `ProfileReleased` : une prise est tombée, la nôtre ou celle d'une autre app.
    Released(u32),
}

async fn serve(words: &Receiver<Word>, know: &Sender<()>) -> zbus::Result<()> {
    let bus = Connection::system().await?;
    let Some(service) = service(&bus).await else {
        return Ok(());
    };
    let mut releases = service.receive_signal("ProfileReleased").await?;
    OFFERED.store(1, Ordering::Relaxed);
    let _ = know.try_send(());
    let mut ledger = Ledger::default();
    loop {
        // Une prise tombée passe avant un mot de l'app : ce qu'une main a repris ne se rend pas.
        let release = async {
            let signal = releases.next().await?;
            Some(Event::Released(signal.body().deserialize().unwrap_or(0)))
        };
        let word = async { words.recv().await.ok().map(Event::Word) };
        match smol::future::or(release, word).await {
            None => return Ok(()),
            Some(Event::Released(cookie)) => {
                let on_battery = calm::energy().source == Source::Battery;
                if ledger.taken_back(cookie, on_battery) {
                    log::info!("mode performances : un autre profil a été choisi, il l'emporte");
                }
            }
            Some(Event::Word(mut word)) => {
                // Le dernier mot seul compte ; un réglage changé entre-temps aussi.
                while let Ok(later) = words.try_recv() {
                    word = Word {
                        chosen: word.chosen || later.chosen,
                        ..later
                    };
                }
                if word.chosen {
                    ledger.forget();
                }
                obey(word.ask, &mut ledger, &service).await;
            }
        }
    }
}

async fn obey(ask: Ask, ledger: &mut Ledger, service: &Proxy<'_>) {
    let seen = if ledger.needs_a_look(ask) {
        look(service).await
    } else {
        Seen::default()
    };
    match ledger.step(ask, &seen) {
        Step::Nothing => {}
        Step::Hold => {
            // Ce que ce menu montre à qui demande pourquoi.
            let reason = t!("mueSettings:entries.performanceMode.reason");
            match service.call("HoldProfile", &(PERFORMANCE, reason, APP)).await {
                Ok(cookie) => {
                    log::info!("mode performances : tenu (le PC était en « {} »)", seen.active);
                    ledger.held(cookie, seen);
                }
                Err(err) => log::info!("mode performances : refusé : {err}"),
            }
        }
        Step::Release(cookie) => {
            // Repris à l'instant par une main : le refus ne change rien, le prochain regard le verra (`ledger.rs`).
            let _ = service.call::<_, _, ()>("ReleaseProfile", &(cookie,)).await;
            ledger.released();
            log::info!("mode performances : rendu");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(name: &'static str) -> HashMap<String, OwnedValue> {
        let value = Value::from(name).try_to_owned().expect("une valeur simple");
        HashMap::from([("Profile".to_owned(), value)])
    }

    #[test]
    fn the_row_needs_a_performance_profile() {
        assert!(offers(&[
            profile("power-saver"),
            profile("balanced"),
            profile("performance")
        ]));
        assert!(!offers(&[profile("power-saver"), profile("balanced")]));
        assert!(!offers(&[]));
    }
}
