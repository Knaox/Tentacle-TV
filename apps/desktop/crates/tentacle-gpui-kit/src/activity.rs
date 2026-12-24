//! CONTRAT PARTAGÉ DU LOT : l'activité réseau du prototype — requêtes au
//! serveur ET images, décodage compris. C'est sur elle que le banc lit « la
//! page est au calme », comme il le lit sur le réseau de la page côté CEF.
//!
//! Qui charge quoi que ce soit garde un `track()` vivant du départ de la
//! requête jusqu'à ce que son résultat soit prêt à être dessiné (octets reçus
//! ET image décodée). Le banc ne lit que `in_flight`, `started`, `idle_ms`.

// Le socle n'appelle rien d'ici : les axes « coquille » et « mesures » le font.
#![allow(dead_code)]

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

static IN_FLIGHT: AtomicUsize = AtomicUsize::new(0);
static STARTED: AtomicUsize = AtomicUsize::new(0);
static LAST_ACTIVITY_MS: AtomicU64 = AtomicU64::new(0);
static ORIGIN: OnceLock<Instant> = OnceLock::new();

fn now_ms() -> u64 {
    ORIGIN.get_or_init(Instant::now).elapsed().as_millis() as u64
}

/// Une charge en cours : « en vol » tant que cette garde vit.
pub struct InFlight(());

/// À prendre AVANT le départ de la requête ; se relâche en tombant.
pub fn track() -> InFlight {
    STARTED.fetch_add(1, Ordering::SeqCst);
    IN_FLIGHT.fetch_add(1, Ordering::SeqCst);
    LAST_ACTIVITY_MS.store(now_ms(), Ordering::SeqCst);
    InFlight(())
}

impl Drop for InFlight {
    fn drop(&mut self) {
        IN_FLIGHT.fetch_sub(1, Ordering::SeqCst);
        LAST_ACTIVITY_MS.store(now_ms(), Ordering::SeqCst);
    }
}

/// Charges en vol à cet instant.
pub fn in_flight() -> usize {
    IN_FLIGHT.load(Ordering::SeqCst)
}

/// Charges parties depuis le lancement.
pub fn started() -> usize {
    STARTED.load(Ordering::SeqCst)
}

/// Millisecondes depuis le dernier départ ou la dernière fin de charge.
pub fn idle_ms() -> u64 {
    now_ms().saturating_sub(LAST_ACTIVITY_MS.load(Ordering::SeqCst))
}

/// Attend le repos de l'app : rien en vol pendant `QUIET`, dix secondes au plus. Pour ce qui se lit d'avance sans
/// passer devant ce que la page demande.
pub async fn calm(cx: &mut gpui::AsyncApp) {
    const STEP: Duration = Duration::from_millis(100);
    const QUIET: u32 = 5;
    const MOST: u32 = 100;
    let mut quiet = 0;
    for _ in 0..MOST {
        cx.background_executor().timer(STEP).await;
        quiet = if in_flight() == 0 { quiet + 1 } else { 0 };
        if quiet >= QUIET {
            return;
        }
    }
}

// ── Les PREMIERS chargements de la page d'arrivée (`pageSettled.ts`) ─────────────────────────────
//
// La page d'arrivée, déjà montrée, n'est complète qu'avec SES données : les demandes en premier
// chargement (rien à montrer encore) parties APRÈS sa naissance. Ni un rafraîchissement d'une valeur
// déjà montrée (le cache la sert), ni une image, ni ce que la page quittée ou la barre demandent n'y
// comptent (D-7, D-8).

thread_local! {
    static EPOCH: Cell<u64> = const { Cell::new(0) };
    static ASIDE: Cell<bool> = const { Cell::new(false) };
    static FIRST_LOADS: RefCell<HashMap<u64, usize>> = RefCell::new(HashMap::new());
}

/// Une page d'arrivée naît (la coquille) : les premiers chargements demandés ensuite sont les siens.
pub fn begin_page() {
    EPOCH.set(EPOCH.get() + 1);
    FIRST_LOADS.with_borrow_mut(|loads| loads.retain(|_, count| *count > 0));
}

/// Un premier chargement : la page n'a encore rien à montrer de cette donnée.
pub struct FirstLoad {
    epoch: u64,
    _flight: InFlight,
}

/// Ce que `ask` demande ne compte PAS dans l'arrivée de la page : elle ne le montre pas tout de suite (le
/// document d'une autre rubrique, lu d'avance).
pub fn aside<R>(ask: impl FnOnce() -> R) -> R {
    let before = ASIDE.replace(true);
    let made = ask();
    ASIDE.set(before);
    made
}

/// À prendre AVANT le départ d'une demande dont la vue n'a encore AUCUNE valeur.
pub fn first_load() -> FirstLoad {
    // Demandée à côté : le numéro d'aucune page.
    let epoch = if ASIDE.get() { u64::MAX } else { EPOCH.get() };
    FIRST_LOADS.with_borrow_mut(|loads| *loads.entry(epoch).or_default() += 1);
    FirstLoad {
        epoch,
        _flight: track(),
    }
}

impl Drop for FirstLoad {
    fn drop(&mut self) {
        FIRST_LOADS.with_borrow_mut(|loads| {
            if let Some(count) = loads.get_mut(&self.epoch) {
                *count = count.saturating_sub(1);
            }
        });
    }
}

/// Les premiers chargements en cours de la DERNIÈRE page née.
pub fn page_first_loads() -> usize {
    let epoch = EPOCH.get();
    FIRST_LOADS.with_borrow(|loads| loads.get(&epoch).copied().unwrap_or(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_first_loads_of_the_arriving_page_count() {
        let before = first_load();
        begin_page();
        assert_eq!(
            page_first_loads(),
            0,
            "une demande d'avant sa naissance n'est pas la sienne"
        );
        let mine = first_load();
        let _refresh = track();
        assert_eq!(page_first_loads(), 1, "un rafraîchissement ne compte pas");
        drop(before);
        assert_eq!(page_first_loads(), 1);
        let other = aside(first_load);
        assert_eq!(
            page_first_loads(),
            1,
            "lue d'avance pour plus tard : elle ne retient rien"
        );
        drop(other);
        drop(mine);
        assert_eq!(page_first_loads(), 0);
    }
}
