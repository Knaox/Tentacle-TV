//! LA TAILLE DES CARTES DU MOMENT (Apparence, « Taille des cartes ») : une seule pour toute l'app — rangées,
//! grilles, recherche, fiches, pages d'extension. Le réglage est au COMPTE (`home-layout`, `cardDensity`) ;
//! l'appareil en garde la dernière valeur connue, par profil, pour que la première image soit déjà à la bonne
//! taille, sans attendre le serveur.
//!
//! ```ignore
//! let columns = density::current().columns(normal);   // une grille
//! density::choose(CardSize::Large, cx);               // le réglage : tout se redessine
//! ```
use std::sync::atomic::{AtomicU8, AtomicU64, Ordering};

use gpui::App;

use super::sizes::CardSize;
use crate::{device, session};

/// `tentacle_card_density:<profil>` : la dernière valeur connue (`compact`, `normal`, `large`).
const KEY: &str = "tentacle_card_density";

static CURRENT: AtomicU8 = AtomicU8::new(1);
/// Change à chaque choix : une lecture partie avant lui ne le défait pas.
static CHOICES: AtomicU64 = AtomicU64::new(0);

/// La taille du moment.
pub fn current() -> CardSize {
    match CURRENT.load(Ordering::Relaxed) {
        0 => CardSize::Small,
        2 => CardSize::Large,
        _ => CardSize::Medium,
    }
}

fn show(size: CardSize, cx: &mut App) {
    if current() != size {
        CURRENT.store(size as u8, Ordering::Relaxed);
        cx.refresh_windows();
    }
}

fn key(cx: &App) -> Option<String> {
    let user = session::view(cx)?.user_id.replace('-', "").to_ascii_lowercase();
    (!user.is_empty()).then(|| format!("{KEY}:{user}"))
}

/// Ce que l'appareil sait de ce profil, porté tout de suite (la séance vient de changer).
pub fn recall(cx: &mut App) {
    let known = key(cx).and_then(|key| device::get(&key, cx));
    show(
        known.map_or(CardSize::Medium, |density| CardSize::from_density(&density)),
        cx,
    );
}

/// Le choix de l'utilisateur : porté partout tout de suite.
pub fn choose(size: CardSize, cx: &mut App) {
    CHOICES.fetch_add(1, Ordering::Relaxed);
    keep(size, cx);
}

/// À prendre AVANT de lire le compte, à rendre avec sa réponse.
#[derive(Clone, Copy, Debug)]
pub struct Reading(u64);

pub fn reading() -> Reading {
    Reading(CHOICES.load(Ordering::Relaxed))
}

/// Ce que le compte vient de répondre ; sans effet si un choix a été fait entre-temps.
pub fn told(density: &str, asked: Reading, cx: &mut App) {
    if asked.0 == CHOICES.load(Ordering::Relaxed) {
        keep(CardSize::from_density(density), cx);
    }
}

fn keep(size: CardSize, cx: &mut App) {
    if let Some(key) = key(cx)
        && device::get(&key, cx).as_deref() != Some(size.density())
    {
        device::set(&key, size.density(), cx);
    }
    show(size, cx);
}
