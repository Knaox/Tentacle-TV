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
//! Le budget : **64 Mio devant, 32 Mio derrière, rien de prêté** — 96 Mio au pire. Et quand le
//! débit du flux est connu (la séance le dit : `behind_bytes_for`), l'arrière se compte en
//! SECONDES — 20 s, entre 8 et 32 Mio.
//!
//! | Flux                         | Devant           | Derrière        | Tenu    |
//! |------------------------------|------------------|-----------------|---------|
//! | 4,4 Mbit/s (palier 720p)     | 30 s (16 Mio)    | 20 s (10 Mio)   | 26 Mio  |
//! | 8 Mbit/s (HD, transcodage)   | 30 s (29 Mio)    | 20 s (19 Mio)   | 48 Mio  |
//! | 20 Mbit/s (HD, remux)        | 27 s (64 Mio)    | 13 s (32 Mio)   | 96 Mio  |
//! | 60 Mbit/s (UHD HDR, remux)   | 9 s (64 Mio)     | 4,5 s (32 Mio)  | 96 Mio  |
//! | 80 Mbit/s (UHD, pic)         | 6,7 s (64 Mio)   | 3,4 s (32 Mio)  | 96 Mio  |
//!
//! Ce que l'on garde : au-dessous de 17 Mbit/s, les 30 s d'avance de la référence, et jusqu'à
//! 20 Mbit/s le retour de 10 s des flèches sans réseau (10 s et un groupe d'images). Débit
//! inconnu (fichier du disque, banc) : 32 Mio derrière, comme avant.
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
/// La réserve arrière (`demuxer-max-back-bytes`), sans rien d'emprunté à l'avance : le PLAFOND, et
/// la valeur d'un flux dont on ne connaît pas le débit.
pub const BEHIND_BYTES: &str = "32MiB";

/// La réserve arrière d'un flux dont on CONNAÎT le débit se compte en secondes : le retour de 10 s
/// des flèches et un groupe d'images entier (10 s au pire : un réencodage x265), pas davantage.
/// Sans cela un flux léger gardait derrière lui bien plus qu'il ne sert — 32 Mio, c'est 58 s d'un
/// palier transcodé à 4,4 Mbit/s (mesuré le 3 déc. 2026 sur un vrai transcodage de Jellyfin : la
/// mémoire montait encore une minute après le changement de qualité), 2 min d'un palier à 2 Mbit/s.
const BEHIND_SECONDS: f64 = 20.0;
/// Le plancher : un flux très léger garde quand même de quoi tenir une image clé et sa suite.
const BEHIND_FLOOR_BYTES: f64 = 8.0 * 1024.0 * 1024.0;
const BEHIND_CEILING_BYTES: f64 = 32.0 * 1024.0 * 1024.0;

/// `demuxer-max-back-bytes` pour un flux de `bitrate_bps` bit/s (le débit TOTAL : image et son) ;
/// débit inconnu ou insensé : le plafond. Jamais au-dessus du plafond : un flux lourd garde le
/// budget d'avant.
pub fn behind_bytes_for(bitrate_bps: Option<f64>) -> String {
    match bitrate_bps.filter(|bps| bps.is_finite() && *bps > 0.0) {
        Some(bps) => {
            let wanted = bps / 8.0 * BEHIND_SECONDS;
            format!("{:.0}", wanted.clamp(BEHIND_FLOOR_BYTES, BEHIND_CEILING_BYTES))
        }
        None => BEHIND_BYTES.to_owned(),
    }
}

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
    fn a_light_stream_keeps_seconds_behind_never_the_whole_ceiling() {
        let bytes = |bps: f64| behind_bytes_for(Some(bps)).parse::<f64>().expect("des octets");
        let ceiling = mib(BEHIND_BYTES) * 1024.0 * 1024.0;
        // Un palier transcodé à 4,4 Mbit/s : 20 s (11 Mo), plus 58 s.
        assert!((bytes(4_400_000.0) - 11_000_000.0).abs() < 1.0);
        // Le retour de 10 s et un groupe d'images de 10 s tiennent toujours.
        for bps in [4_400_000.0, 8_000_000.0, 12_000_000.0] {
            assert!(bytes(bps) * 8.0 / bps >= 20.0 - 1e-6, "{bps}");
        }
        // Un flux lourd garde le plafond, jamais plus ; un flux très léger, le plancher.
        assert_eq!(bytes(60_000_000.0), ceiling);
        assert_eq!(bytes(20_000_000.0), ceiling);
        assert_eq!(bytes(500_000.0), 8.0 * 1024.0 * 1024.0);
        // Débit inconnu, nul ou insensé : le plafond d'avant.
        for unknown in [None, Some(0.0), Some(-1.0), Some(f64::NAN)] {
            assert_eq!(behind_bytes_for(unknown), BEHIND_BYTES);
        }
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
