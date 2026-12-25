//! Linux : le mouvement réduit par le PORTAIL du bureau (GNOME, KDE Plasma et les autres y publient leur réglage), la
//! source du courant par UPower, ou par le noyau si UPower ne répond pas (`linux_supplies.rs`).
//!
//! D-Bus vit sur UN fil à lui, qui s'abonne et dort entre deux changements ; l'app ne lit que des valeurs déjà là et
//! n'attend jamais le bus. Pas de portail (un gestionnaire de fenêtres nu) : `kdeglobals` se lit au lancement ; à
//! défaut, les animations se jouent.
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Condvar, Mutex};
use std::time::Duration;

use smol::stream::StreamExt as _;
use zbus::proxy::{Builder, CacheProperties};
use zbus::zvariant::{OwnedValue, Value};
use zbus::{Connection, Proxy};

use super::{Source, linux_supplies};

const UPOWER: &str = "org.freedesktop.UPower";
const UPOWER_PATH: &str = "/org/freedesktop/UPower";
const PORTAL: &str = "org.freedesktop.portal.Desktop";
const PORTAL_PATH: &str = "/org/freedesktop/portal/desktop";
const PORTAL_SETTINGS: &str = "org.freedesktop.portal.Settings";

/// Les réglages du portail qui coupent les animations d'un bureau Linux. La norme : 1, réduire.
const APPEARANCE: &str = "org.freedesktop.appearance";
const REDUCED_MOTION: &str = "reduced-motion";
/// GNOME : « Animations » ; KDE le recopie pour GTK.
const GNOME: &str = "org.gnome.desktop.interface";
const ENABLE_ANIMATIONS: &str = "enable-animations";
/// KDE Plasma : « Vitesse des animations » tout à droite, 0.
const KDE: &str = "org.kde.kdeglobals.KDE";
const DURATION_FACTOR: &str = "AnimationDurationFactor";

/// Ce que rend le portail : espace de noms → clé → valeur.
type Settings = HashMap<String, HashMap<String, OwnedValue>>;

/// La fenêtre n'attend pas le portail plus longtemps : l'ouverture se jouerait à qui les a coupées.
const FIRST_ANSWER: Duration = Duration::from_millis(60);

static REDUCES: AtomicBool = AtomicBool::new(false);
/// 0 : UPower n'a rien dit ; 1 : secteur ; 2 : batterie.
static UPOWER_SAYS: AtomicU8 = AtomicU8::new(0);
static ANSWERED: (Mutex<bool>, Condvar) = (Mutex::new(false), Condvar::new());

pub(super) fn reduces() -> bool {
    REDUCES.load(Ordering::Relaxed)
}

pub(super) fn source() -> Source {
    match UPOWER_SAYS.load(Ordering::Relaxed) {
        1 => Source::Mains,
        2 => Source::Battery,
        _ => linux_supplies::source(),
    }
}

/// Ouvre le fil du bus.
pub(super) fn watch() {
    let spawned = std::thread::Builder::new().name("calm".into()).spawn(|| {
        zbus::block_on(smol::future::zip(
            async {
                if let Err(err) = follow_portal().await {
                    log::info!("portail des réglages indisponible : {err}");
                    REDUCES.store(kdeglobals_reduces(), Ordering::Relaxed);
                }
                answered();
            },
            async {
                if let Err(err) = follow_upower().await {
                    log::info!("UPower indisponible, la batterie se lit au noyau : {err}");
                }
                UPOWER_SAYS.store(0, Ordering::Relaxed);
            },
        ));
    });
    if spawned.is_err() {
        answered();
    }
}

fn answered() {
    let (said, bell) = &ANSWERED;
    if let Ok(mut said) = said.lock() {
        *said = true;
        bell.notify_all();
    }
}

pub(super) fn wait_for_first_answer() {
    let (said, bell) = &ANSWERED;
    if let Ok(said) = said.lock() {
        let _ = bell.wait_timeout_while(said, FIRST_ANSWER, |said| !*said);
    }
}

async fn follow_upower() -> zbus::Result<()> {
    let bus = Connection::system().await?;
    let upower: Proxy<'_> = Builder::new(&bus)
        .destination(UPOWER)?
        .path(UPOWER_PATH)?
        .interface(UPOWER)?
        .cache_properties(CacheProperties::No)
        .build()
        .await?;
    let properties = zbus::fdo::PropertiesProxy::builder(&bus)
        .destination(UPOWER)?
        .path(UPOWER_PATH)?
        .build()
        .await?;
    // S'abonner avant de lire : un changement entre les deux n'est pas perdu.
    let mut changes = properties.receive_properties_changed().await?;
    loop {
        let on_battery: bool = upower.get_property("OnBattery").await?;
        UPOWER_SAYS.store(if on_battery { 2 } else { 1 }, Ordering::Relaxed);
        if changes.next().await.is_none() {
            return Ok(());
        }
    }
}

async fn follow_portal() -> zbus::Result<()> {
    let bus = Connection::session().await?;
    let portal: Proxy<'_> = Builder::new(&bus)
        .destination(PORTAL)?
        .path(PORTAL_PATH)?
        .interface(PORTAL_SETTINGS)?
        .cache_properties(CacheProperties::No)
        .build()
        .await?;
    let mut changes = portal.receive_signal("SettingChanged").await?;
    let spaces = [APPEARANCE, GNOME, KDE];
    loop {
        // Tout se relit : Plasma n'annonce que la clé de la norme, jamais la sienne.
        let all: Settings = portal.call("ReadAll", &(spaces.as_slice(),)).await?;
        REDUCES.store(asks_calm(&all), Ordering::Relaxed);
        answered();
        loop {
            let Some(change) = changes.next().await else {
                return Ok(());
            };
            let space = change
                .body()
                .deserialize::<(String, String, OwnedValue)>()
                .map(|(space, _, _)| space);
            if space.is_ok_and(|space| spaces.contains(&space.as_str())) {
                break;
            }
        }
    }
}

/// PUR : ce bureau demande-t-il moins de mouvement ? La clé de KDE ne compte que sans la norme : le portail de Plasma
/// garde l'ancienne valeur de la sienne jusqu'à la fin de la session (relevé le 25/12/2026, Plasma 6).
fn asks_calm(all: &Settings) -> bool {
    let value = |space: &str, key: &str| all.get(space).and_then(|space| space.get(key));
    let cut = |space: &str, key: &str| value(space, key).is_some_and(|value| cuts(key, value));
    let norm = value(APPEARANCE, REDUCED_MOTION).is_some();
    cut(APPEARANCE, REDUCED_MOTION) || cut(GNOME, ENABLE_ANIMATIONS) || (!norm && cut(KDE, DURATION_FACTOR))
}

/// PUR : cette valeur coupe-t-elle les animations ? Une clé retirée, ou d'un autre type : non.
fn cuts(key: &str, value: &Value<'_>) -> bool {
    match (key, value) {
        (_, Value::Value(inner)) => cuts(key, inner),
        (REDUCED_MOTION, Value::U32(asked)) => *asked == 1,
        (ENABLE_ANIMATIONS, Value::Bool(on)) => !on,
        (DURATION_FACTOR, Value::Str(factor)) => is_zero(factor),
        _ => false,
    }
}

fn is_zero(factor: &str) -> bool {
    factor.trim().parse::<f64>().is_ok_and(|factor| factor <= 0.0)
}

fn kdeglobals_reduces() -> bool {
    let config = std::env::var_os("XDG_CONFIG_HOME").map_or_else(
        || std::path::PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".config"),
        Into::into,
    );
    std::fs::read_to_string(config.join("kdeglobals")).is_ok_and(|text| kdeglobals_cuts(&text))
}

/// PUR : `AnimationDurationFactor=0` dans le groupe `[KDE]`.
fn kdeglobals_cuts(text: &str) -> bool {
    text.lines()
        .map(str::trim)
        .skip_while(|line| *line != "[KDE]")
        .skip(1)
        .take_while(|line| !line.starts_with('['))
        .filter_map(|line| line.split_once('='))
        .any(|(key, factor)| key.trim() == DURATION_FACTOR && is_zero(factor))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_desktop_says_it_in_its_own_words() {
        assert!(cuts("reduced-motion", &Value::U32(1)));
        assert!(!cuts("reduced-motion", &Value::U32(0)));
        assert!(cuts("enable-animations", &Value::Bool(false)));
        assert!(!cuts("enable-animations", &Value::Bool(true)));
        assert!(cuts(DURATION_FACTOR, &Value::from("0")));
        assert!(!cuts(DURATION_FACTOR, &Value::from("0.5")));
        // Un portail d'avant emballe la valeur une fois de plus.
        assert!(cuts("reduced-motion", &Value::Value(Box::new(Value::U32(1)))));
    }

    fn desktop(values: &[(&str, &str, Value<'static>)]) -> Settings {
        let mut all = Settings::new();
        for (space, key, value) in values {
            let value = value.try_to_owned().expect("une valeur simple");
            all.entry((*space).into()).or_default().insert((*key).into(), value);
        }
        all
    }

    #[test]
    fn the_stale_key_of_plasma_never_speaks_over_the_norm() {
        let plasma = |norm: u32, factor: &'static str| {
            asks_calm(&desktop(&[
                (APPEARANCE, REDUCED_MOTION, Value::U32(norm)),
                (KDE, DURATION_FACTOR, Value::from(factor)),
            ]))
        };
        assert!(!plasma(0, "0"), "le portail garde l'ancienne valeur");
        assert!(plasma(1, "1"));
        // Un Plasma d'avant la norme.
        assert!(asks_calm(&desktop(&[(KDE, DURATION_FACTOR, Value::from("0"))])));
    }

    #[test]
    fn gnome_cuts_them_by_either_setting_and_nothing_said_plays_them() {
        assert!(asks_calm(&desktop(&[
            (APPEARANCE, REDUCED_MOTION, Value::U32(0)),
            (GNOME, ENABLE_ANIMATIONS, Value::Bool(false)),
        ])));
        assert!(!asks_calm(&desktop(&[(GNOME, ENABLE_ANIMATIONS, Value::Bool(true))])));
        assert!(!asks_calm(&Settings::new()));
    }

    #[test]
    fn a_removed_or_strange_value_never_cuts_them() {
        assert!(!cuts(DURATION_FACTOR, &Value::from("")));
        assert!(!cuts(DURATION_FACTOR, &Value::from("vite")));
        assert!(!cuts("reduced-motion", &Value::Bool(true)));
        assert!(!cuts("color-scheme", &Value::U32(1)));
    }

    #[test]
    fn kdeglobals_counts_only_in_its_own_group() {
        assert!(kdeglobals_cuts(
            "[General]\nx=1\n\n[KDE]\nSingleClick=false\nAnimationDurationFactor=0\n"
        ));
        assert!(!kdeglobals_cuts("[KDE]\nAnimationDurationFactor=1.41\n"));
        assert!(!kdeglobals_cuts("[KDE]\nx=1\n[Autre]\nAnimationDurationFactor=0\n"));
        assert!(!kdeglobals_cuts(""));
    }
}
