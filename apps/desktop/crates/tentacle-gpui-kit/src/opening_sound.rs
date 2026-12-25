//! LE SON DE L'OUVERTURE, entre la coquille, qui sait QUAND (l'heure de l'appui, dès qu'elle est sûre), et le lecteur,
//! qui sait JOUER. Aucun des deux ne connaît l'autre ; sans lecteur branché, l'ouverture est muette.
use std::cell::Cell;
use std::time::Instant;

/// Ce que le lecteur sait faire du son.
#[derive(Clone, Copy)]
pub struct Sound {
    /// L'ouverture commence : il se prépare, sans rien retenir.
    pub prepare: fn(),
    /// Il part à cette heure-ci, à la milliseconde.
    pub start: fn(Instant),
    /// L'ouverture est pressée : il s'éteint.
    pub cut: fn(),
}

thread_local! {
    static PLUGGED: Cell<Option<Sound>> = const { Cell::new(None) };
}

pub fn plug(sound: Sound) {
    PLUGGED.set(Some(sound));
}

pub fn prepare() {
    if let Some(sound) = PLUGGED.get() {
        (sound.prepare)();
    }
}

pub fn start(at: Instant) {
    if let Some(sound) = PLUGGED.get() {
        (sound.start)(at);
    }
}

pub fn cut() {
    if let Some(sound) = PLUGGED.get() {
        (sound.cut)();
    }
}
