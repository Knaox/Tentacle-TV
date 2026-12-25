//! Le profil d'énergie TENU par D-Bus (`HoldProfile`), sur un fil à lui : l'app n'attend jamais le bus. Le fil ne naît
//! que si le réglage est allumé, ou si sa ligne se montre.
use std::cell::OnceCell;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU8, Ordering};

use gpui::App;
use smol::channel::{Receiver, Sender};
use zbus::proxy::{Builder, CacheProperties};
use zbus::zvariant::{OwnedValue, Value};
use zbus::{Connection, Proxy};

/// Le nom d'aujourd'hui, puis celui d'avant (`tuned-ppd` sert les deux).
const SERVICES: [(&str, &str); 2] = [
    (
        "org.freedesktop.UPower.PowerProfiles",
        "/org/freedesktop/UPower/PowerProfiles",
    ),
    ("net.hadess.PowerProfiles", "/net/hadess/PowerProfiles"),
];
const PERFORMANCE: &str = "performance";
/// Ce que le bureau montre à qui demande pourquoi le profil est tenu, et par qui (`linux/tree.sh` : le `.desktop`).
const REASON: &str = "Tentacle TV est ouvert";
const APP: &str = "tentacle-tv";

/// 0 : pas encore demandé ; 1 : offert ; 2 : non.
static OFFERED: AtomicU8 = AtomicU8::new(0);

thread_local! {
    static LINE: OnceCell<Line> = const { OnceCell::new() };
}

/// Le fil : ce que l'app veut, et la réponse à « offert ? ».
struct Line {
    wants: Sender<bool>,
    known: Receiver<()>,
}

fn with_line<R>(f: impl FnOnce(&Line) -> R) -> R {
    LINE.with(|line| {
        f(line.get_or_init(|| {
            let (wants, wanted) = smol::channel::unbounded();
            let (know, known) = smol::channel::bounded(1);
            let spawned = std::thread::Builder::new().name("power".into()).spawn(move || {
                zbus::block_on(async {
                    if let Err(err) = serve(&wanted, &know).await {
                        log::info!("profil d'énergie : {err}");
                    }
                    let _ = OFFERED.compare_exchange(0, 2, Ordering::Relaxed, Ordering::Relaxed);
                    let _ = know.try_send(());
                });
            });
            if spawned.is_err() {
                OFFERED.store(2, Ordering::Relaxed);
            }
            Line { wants, known }
        }))
    })
}

/// Ce que l'app veut à cet instant. Tant qu'elle n'a rien demandé, aucun fil.
pub(super) fn ask(want: bool) {
    let asleep = LINE.with(|line| line.get().is_none());
    if want || !asleep {
        with_line(|line| {
            let _ = line.wants.try_send(want);
        });
    }
}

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
        let profiles = proxy.get_property::<Vec<HashMap<String, OwnedValue>>>("Profiles").await;
        if profiles.is_ok_and(|profiles| offers(&profiles)) {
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

async fn serve(wanted: &Receiver<bool>, know: &Sender<()>) -> zbus::Result<()> {
    let bus = Connection::system().await?;
    let Some(service) = service(&bus).await else {
        return Ok(());
    };
    OFFERED.store(1, Ordering::Relaxed);
    let _ = know.try_send(());
    let mut held: Option<u32> = None;
    while let Ok(mut want) = wanted.recv().await {
        // Le dernier mot seul compte.
        while let Ok(later) = wanted.try_recv() {
            want = later;
        }
        match (want, held) {
            (true, None) => {
                held = service.call("HoldProfile", &(PERFORMANCE, REASON, APP)).await.ok();
                log::info!("mode performances : {}", if held.is_some() { "tenu" } else { "refusé" });
            }
            (false, Some(cookie)) => {
                // Un profil choisi à la main l'a déjà repris : le refus ne change rien.
                let _ = service.call::<_, _, ()>("ReleaseProfile", &(cookie,)).await;
                held = None;
                log::info!("mode performances : rendu");
            }
            _ => {}
        }
    }
    Ok(())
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
