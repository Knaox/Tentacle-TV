//! LA RÉSERVE SUR DISQUE de mpv (M-3, vague 4M) : l'avance d'une lecture se compte en MINUTES sans
//! reprendre de mémoire.
//!
//! Le constat : depuis le budget d'octets de la vague 4K (64 Mio devant), un film à 20 Mbit/s
//! n'avait plus que 27 s d'avance, un UHD à 60 Mbit/s 9 s — la barre de préchargement « très
//! basse ». Avant ce budget elle montait à 512 Mio, et la mémoire d'une lecture avec.
//!
//! mpv sait ranger les paquets du flux dans un FICHIER (`cache-on-disk`) : la mémoire ne garde que
//! leur fiche (ce que `demuxer-max-bytes` borne alors : quelques dizaines de Mo par heure), et
//! c'est `cache-secs` qui borne l'avance. Deux limites de ce fichier (`demux/cache.c`) :
//! - il ne fait que GRANDIR : ce que mpv élague n'est jamais rendu au disque avant la fermeture du
//!   flux — une lecture écrit, au pire, tout ce qu'elle a lu ;
//! - il n'a aucun plafond à lui.
//!
//! La règle :
//! - l'AVANCE visée vaut dix minutes, bornée par deux Gio d'avance sur le disque (un flux très
//!   lourd avance moins loin en secondes), jamais moins de deux minutes ; débit inconnu : cinq ;
//! - le FICHIER d'une lecture a un plafond : seize Gio, et jamais au point de laisser moins de
//!   huit Gio libres sur le disque du profil. Au plafond, la lecture CONTINUE sans coupure : mpv
//!   cesse d'écrire et retrouve sa réserve en mémoire (le budget d'avant) jusqu'au fichier suivant ;
//! - un fichier DE L'APPAREIL (titre gardé hors ligne) ne passe jamais par là — il est déjà sur le
//!   disque — ni une lecture sans dossier de cache, ni un disque presque plein.
//!
//! | Flux                        | Avance            | Sur le disque, devant | Fichier au plafond après |
//! |-----------------------------|-------------------|-----------------------|--------------------------|
//! | 4,4 Mbit/s (palier 720p)    | 10 min            | 0,33 Go               | jamais (8 h)             |
//! | 8 Mbit/s (HD, transcodage)  | 10 min            | 0,6 Go                | 4 h 46                   |
//! | 20 Mbit/s (HD, remux)       | 10 min            | 1,5 Go                | 1 h 54                   |
//! | 60 Mbit/s (UHD HDR, remux)  | 4 min 46          | 2 Gio                 | 38 min                   |
//! | 80 Mbit/s (UHD, pic)        | 3 min 34          | 2 Gio                 | 28 min                   |

/// L'avance visée (secondes) : dix minutes.
pub const AHEAD_TARGET_S: f64 = 600.0;
/// L'avance d'un flux si lourd que le budget d'octets en donnerait moins (secondes).
pub const AHEAD_FLOOR_S: f64 = 120.0;
/// L'avance d'un flux dont on ne connaît pas le débit (secondes).
pub const AHEAD_UNKNOWN_S: u32 = 300;
/// L'avance de la réserve en MÉMOIRE (secondes) : celle du budget d'octets d'avant.
pub const MEMORY_AHEAD_S: u32 = 30;
/// Ce que l'avance peut tenir sur le disque (octets) : deux Gio.
pub const AHEAD_BUDGET_BYTES: f64 = 2.0 * GIB as f64;
/// Le plafond du fichier d'une lecture (octets).
pub const FILE_CEILING_BYTES: u64 = 16 * GIB;
/// Ce que le disque du profil garde toujours de libre (octets).
pub const FREE_FLOOR_BYTES: u64 = 8 * GIB;
/// Sous cette place utilisable, la réserve ne passe pas par le disque (octets).
pub const MIN_ROOM_BYTES: u64 = 2 * GIB;

const GIB: u64 = 1024 * 1024 * 1024;

/// L'avance visée pour un flux de `bitrate_bps` bit/s (le débit TOTAL), en secondes.
pub fn ahead_seconds(bitrate_bps: Option<f64>) -> u32 {
    match bitrate_bps.filter(|bps| bps.is_finite() && *bps > 0.0) {
        Some(bps) => (AHEAD_BUDGET_BYTES * 8.0 / bps).clamp(AHEAD_FLOOR_S, AHEAD_TARGET_S) as u32,
        None => AHEAD_UNKNOWN_S,
    }
}

/// Où va la réserve d'une lecture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plan {
    /// En mémoire, sous le budget d'octets (`MEMORY_AHEAD_S` d'avance au plus).
    Memory,
    /// Dans un fichier du dossier de cache, qui ne dépassera pas `file_ceiling_bytes`.
    Disk { file_ceiling_bytes: u64 },
}

/// Le plan d'une ouverture : `local` — le flux est un fichier de l'appareil ; `has_dir` — un
/// dossier de cache est posé ; `free_bytes` — la place libre du disque de ce dossier (`None` :
/// inconnue, on ne s'y risque pas).
pub fn plan(local: bool, has_dir: bool, free_bytes: Option<u64>) -> Plan {
    let room = free_bytes.map_or(0, |free| free.saturating_sub(FREE_FLOOR_BYTES));
    if local || !has_dir || room < MIN_ROOM_BYTES {
        return Plan::Memory;
    }
    Plan::Disk {
        file_ceiling_bytes: room.min(FILE_CEILING_BYTES),
    }
}

/// En cours de lecture : le fichier (`file_bytes`) peut-il encore grandir ? Faux au plafond, ou
/// dès que le disque n'a plus sa place libre (un autre programme l'a remplie) — la réserve repasse
/// alors en mémoire, sans coupure. Place inconnue : seul le plafond compte.
pub fn keeps_writing(file_bytes: u64, file_ceiling_bytes: u64, free_bytes: Option<u64>) -> bool {
    file_bytes < file_ceiling_bytes && free_bytes.is_none_or(|free| free > FREE_FLOOR_BYTES)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_twenty_megabit_film_gets_ten_minutes_ahead_and_never_less_than_five() {
        assert_eq!(ahead_seconds(Some(20_000_000.0)), 600);
        assert!(ahead_seconds(Some(20_000_000.0)) >= 300);
        // Un flux léger ne va pas plus loin que la visée ; un flux lourd, aussi loin que deux Gio.
        assert_eq!(ahead_seconds(Some(4_400_000.0)), 600);
        assert_eq!(ahead_seconds(Some(60_000_000.0)), 286);
        assert_eq!(ahead_seconds(Some(80_000_000.0)), 214);
        // Jamais moins de deux minutes, même au-delà de tout débit réel.
        assert_eq!(ahead_seconds(Some(400_000_000.0)), 120);
        // Débit inconnu, nul ou insensé : cinq minutes.
        for unknown in [None, Some(0.0), Some(-1.0), Some(f64::NAN), Some(f64::INFINITY)] {
            assert_eq!(ahead_seconds(unknown), AHEAD_UNKNOWN_S);
        }
    }

    #[test]
    fn the_ahead_never_holds_more_than_its_budget_on_disk() {
        for bps in [2e6, 8e6, 20e6, 40e6, 60e6, 80e6, 136e6] {
            let bytes = f64::from(ahead_seconds(Some(bps))) * bps / 8.0;
            assert!(bytes <= AHEAD_BUDGET_BYTES + 1.0, "{bps}");
        }
    }

    #[test]
    fn a_stream_goes_to_disk_only_with_a_folder_and_room_to_spare() {
        let free = |gib: u64| Some(gib * GIB);
        assert_eq!(
            plan(false, true, free(135)),
            Plan::Disk {
                file_ceiling_bytes: FILE_CEILING_BYTES
            }
        );
        // Un disque plus étroit : le fichier s'arrête avant d'entamer les huit Gio gardés libres.
        assert_eq!(
            plan(false, true, free(14)),
            Plan::Disk {
                file_ceiling_bytes: 6 * GIB
            }
        );
        // Trop peu de place, place inconnue, pas de dossier : la mémoire, comme avant.
        assert_eq!(plan(false, true, free(9)), Plan::Memory);
        assert_eq!(plan(false, true, free(2)), Plan::Memory);
        assert_eq!(plan(false, true, None), Plan::Memory);
        assert_eq!(plan(false, false, free(135)), Plan::Memory);
        // Un fichier de l'appareil ne se recopie jamais sur le disque.
        assert_eq!(plan(true, true, free(135)), Plan::Memory);
    }

    #[test]
    fn the_file_stops_growing_at_its_ceiling_or_when_the_disk_fills_up() {
        let ceiling = FILE_CEILING_BYTES;
        assert!(keeps_writing(0, ceiling, Some(100 * GIB)));
        assert!(keeps_writing(ceiling - 1, ceiling, Some(100 * GIB)));
        assert!(!keeps_writing(ceiling, ceiling, Some(100 * GIB)));
        // Le disque s'est rempli par ailleurs : on s'arrête avant le plafond.
        assert!(!keeps_writing(GIB, ceiling, Some(FREE_FLOOR_BYTES)));
        assert!(keeps_writing(GIB, ceiling, Some(FREE_FLOOR_BYTES + 1)));
        // Place illisible en cours de route : le plafond seul.
        assert!(keeps_writing(GIB, ceiling, None));
        assert!(!keeps_writing(ceiling, ceiling, None));
    }
}
