//! La RÉSERVE du démultiplexeur : ce que mpv garde du flux en mémoire SYSTÈME — devant, pour
//! absorber une baisse du réseau ; derrière, pour revenir en arrière sans le réseau. C'était le
//! premier poste d'une lecture : mesuré le 3 déc. 2026 (banc `mem`, film 4K HDR10 à 60 Mbit/s
//! servi en HTTP), 517 Mio tenus après 40 s et la mémoire du processus à 1 017 Mo — le « 1 Go
//! rien que pour la lecture ». Une mire à 13 Mbit/s de 20 s ne le montrait pas.
//!
//! Deux règles de mpv font le compte (`demux/demux.c`) :
//! - l'avance s'arrête à la PREMIÈRE des deux bornes, `cache-secs` ou `demuxer-max-bytes` ;
//! - l'arrière a `demuxer-max-back-bytes`, PLUS ce que l'avance n'utilise pas de son plafond
//!   (`demuxer-donate-buffer`, allumé d'office) : avec 512 Mio de plafond, toute lecture finissait
//!   à 544 Mio, même un film à 5 Mbit/s (en un quart d'heure).
//!
//! Le budget : **64 Mio devant, 32 Mio derrière, rien de prêté** — 96 Mio au pire.
//!
//! | Flux                         | Devant           | Derrière | Tenu    |
//! |------------------------------|------------------|----------|---------|
//! | 8 Mbit/s (HD, transcodage)   | 30 s (29 Mio)    | 33 s     | 61 Mio  |
//! | 20 Mbit/s (HD, remux)        | 27 s (64 Mio)    | 13 s     | 96 Mio  |
//! | 60 Mbit/s (UHD HDR, remux)   | 9 s (64 Mio)     | 4,5 s    | 96 Mio  |
//! | 80 Mbit/s (UHD, pic)         | 6,7 s (64 Mio)   | 3,4 s    | 96 Mio  |
//!
//! Ce que l'on garde : au-dessous de 17 Mbit/s, les 30 s d'avance de la référence, et jusqu'à
//! 20 Mbit/s le retour de 10 s des flèches sans réseau (10 s et un groupe d'images).
//!
//! Ce que l'on perd, chiffré au même banc (4K HDR à 60 Mbit/s, flux local plafonné à 200 Mbit/s,
//! même position de départ) : hors de la réserve, ce retour de 10 s repasse par le réseau et
//! RECHARGE le flux depuis l'image clé qui précède la cible — 0,29 s au lieu de 0,06 s avec une
//! image clé par seconde (un remux) ; 1,9 s au lieu de 0,3 s avec une image clé toutes les 10 s
//! (un réencodage x265 : 52 Mo à relire, à 25 Mo/s ; quatre à cinq fois moins sur un réseau
//! gigabit). La réserve arrière ne garde que des groupes d'images ENTIERS : un groupe plus gros
//! qu'elle n'y reste pas.
//!
//! Une lecture qui a vidé sa réserve repart dès qu'elle est PLEINE (`cache-pause-wait` ne peut pas
//! demander plus que le budget : mpv reprend quand le démultiplexeur n'a plus rien à lire).

/// L'avance visée, en secondes (`cache-secs`, `demuxer-readahead-secs`).
pub const AHEAD_SECONDS: &str = "30";
/// Le plafond de l'avance (`demuxer-max-bytes`).
pub const AHEAD_BYTES: &str = "64MiB";
/// La réserve arrière (`demuxer-max-back-bytes`), sans rien d'emprunté à l'avance.
pub const BEHIND_BYTES: &str = "32MiB";

#[cfg(test)]
mod tests {
    use super::*;

    fn mib(text: &str) -> f64 {
        text.strip_suffix("MiB")
            .and_then(|n| n.parse().ok())
            .expect("une taille en MiB")
    }

    /// Les secondes que tiennent `bytes` Mio d'un flux à `mbit` Mbit/s.
    fn seconds(bytes: f64, mbit: f64) -> f64 {
        bytes * 1024.0 * 1024.0 * 8.0 / (mbit * 1e6)
    }

    #[test]
    fn a_playback_never_holds_more_than_its_budget() {
        // Le pire : un flux assez gros pour remplir les deux réserves.
        assert!(mib(AHEAD_BYTES) + mib(BEHIND_BYTES) <= 96.0);
    }

    #[test]
    fn an_ordinary_stream_keeps_its_thirty_seconds_ahead() {
        let wanted: f64 = AHEAD_SECONDS.parse().expect("des secondes");
        // Un flux HD courant (8 Mbit/s) tient ses 30 s sous le plafond ; un UHD à 60 Mbit/s garde
        // de quoi passer une coupure de plusieurs secondes.
        assert!(seconds(mib(AHEAD_BYTES), 8.0) >= wanted);
        assert!(seconds(mib(AHEAD_BYTES), 60.0) >= 8.0);
        // Le retour de 10 s reste sans réseau pour un remux HD (20 Mbit/s) : 10 s et un groupe
        // d'images d'une seconde.
        assert!(seconds(mib(BEHIND_BYTES), 20.0) >= 11.0);
    }
}
