//! Linux : d'où vient le courant, et la charge de la machine — par UPower, qui annonce ses changements ; s'il ne répond
//! pas, par le noyau (`linux_supplies.rs`). Suivi sur le fil du bus (`linux.rs`) ; l'app ne lit que des valeurs déjà là.
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

use smol::stream::StreamExt as _;
use zbus::fdo::{PropertiesChangedStream, PropertiesProxy};
use zbus::proxy::{Builder, CacheProperties};
use zbus::{Connection, Proxy};

use super::{Energy, Source, linux_supplies};

const UPOWER: &str = "org.freedesktop.UPower";
const UPOWER_PATH: &str = "/org/freedesktop/UPower";
/// La batterie que montre le bureau : celles de la machine réunies, jamais la pile d'une souris.
const BATTERY: &str = "org.freedesktop.UPower.Device";
const BATTERY_PATH: &str = "/org/freedesktop/UPower/devices/DisplayDevice";

/// 0 : inconnue ; 1 : secteur ; 2 : batterie.
static SOURCE: AtomicU8 = AtomicU8::new(0);
/// En pour cent ; `NO_CHARGE` : pas de batterie, ou elle ne le dit pas.
static CHARGE: AtomicU8 = AtomicU8::new(NO_CHARGE);
const NO_CHARGE: u8 = u8::MAX;
/// UPower ne répond pas : le noyau, lui, n'annonce rien, il se relit (`calm::follow`).
static KERNEL_ONLY: AtomicBool = AtomicBool::new(false);

pub(super) fn get() -> Energy {
    let charge = CHARGE.load(Ordering::Relaxed);
    Energy {
        source: match SOURCE.load(Ordering::Relaxed) {
            1 => Source::Mains,
            2 => Source::Battery,
            _ => Source::Unknown,
        },
        charge: (charge != NO_CHARGE).then_some(charge),
    }
}

/// La charge d'abord : une source neuve ne se lit jamais avec une charge d'avant elle.
fn keep(energy: Energy) {
    CHARGE.store(energy.charge.unwrap_or(NO_CHARGE), Ordering::Relaxed);
    let source = match energy.source {
        Source::Unknown => 0,
        Source::Mains => 1,
        Source::Battery => 2,
    };
    SOURCE.store(source, Ordering::Relaxed);
}

pub(super) fn is_kernel_only() -> bool {
    KERNEL_ONLY.load(Ordering::Relaxed)
}

pub(super) fn read_the_kernel() {
    keep(linux_supplies::read());
}

/// Ne rend la main que si UPower manque ou s'arrête.
pub(super) async fn follow() {
    // Lu pendant que le portail du bureau cherche sa réponse : connu quand la fenêtre s'ouvre.
    read_the_kernel();
    if let Err(err) = follow_upower().await {
        log::info!("UPower indisponible, la batterie se lit au noyau : {err}");
    }
    KERNEL_ONLY.store(true, Ordering::Relaxed);
}

async fn follow_upower() -> zbus::Result<()> {
    let bus = Connection::system().await?;
    let upower = upower_at(&bus, UPOWER_PATH, UPOWER).await?;
    let battery = upower_at(&bus, BATTERY_PATH, BATTERY).await?;
    // S'abonner avant de lire : un changement entre les deux n'est pas perdu.
    let mut changes = smol::stream::or(
        changes_at(&bus, UPOWER_PATH).await?,
        changes_at(&bus, BATTERY_PATH).await?,
    );
    loop {
        let on_battery: bool = upower.get_property("OnBattery").await?;
        let present = battery.get_property("IsPresent").await.unwrap_or(false);
        let percentage: Option<f64> = battery.get_property("Percentage").await.ok();
        keep(Energy {
            source: if on_battery { Source::Battery } else { Source::Mains },
            charge: percentage
                .filter(|_| present)
                .map(|charge| charge.clamp(0.0, 100.0) as u8),
        });
        if changes.next().await.is_none() {
            return Ok(());
        }
    }
}

async fn upower_at(bus: &Connection, path: &'static str, interface: &'static str) -> zbus::Result<Proxy<'static>> {
    Builder::new(bus)
        .destination(UPOWER)?
        .path(path)?
        .interface(interface)?
        .cache_properties(CacheProperties::No)
        .build()
        .await
}

async fn changes_at(bus: &Connection, path: &'static str) -> zbus::Result<PropertiesChangedStream> {
    let properties = PropertiesProxy::builder(bus)
        .destination(UPOWER)?
        .path(path)?
        .build()
        .await?;
    properties.receive_properties_changed().await
}
