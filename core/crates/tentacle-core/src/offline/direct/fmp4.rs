//! Lire, dans un segment fMP4, l'heure à laquelle sa piste VIDÉO commence.
//!
//! C'est ce qui dit si un segment repris se RACCORDE au précédent. Mesuré sur
//! Jellyfin 10.11.11 (`core/contract/jellyfin/offline/`) : un transcodage
//! relancé au segment n ne repart pas à l'heure que dit la liste — Jellyfin
//! pose `-noaccurate_seek` sur tout HLS qui n'est pas en TS, et ffmpeg repart
//! de l'image clé de la source d'AVANT la frontière (8,0 s au lieu de 9,0).
//! Assemblé tel quel, le fichier porterait une seconde en double.
//!
//! On ne lit que ce qu'il faut de l'ISO BMFF : `moov/trak` (`tkhd` : la piste,
//! `mdia/hdlr` : son genre, `mdia/mdhd` : son échelle de temps) dans le
//! segment d'initialisation, `moof/traf` (`tfhd` : la piste, `tfdt` : son
//! heure de départ) dans le segment.

/// Une boîte : son genre, et les bornes de son contenu.
pub(crate) struct BoxSpan {
    pub kind: [u8; 4],
    pub start: usize,
    pub end: usize,
}

/// Les boîtes d'une étendue, dans l'ordre. Une taille qui déborde arrête la
/// lecture : un fichier coupé ne fait jamais lire au-delà de ses octets.
pub(crate) fn boxes(data: &[u8], start: usize, end: usize) -> Vec<BoxSpan> {
    let mut found = Vec::new();
    let mut at = start;
    while at + 8 <= end {
        let size32 = u32::from_be_bytes([data[at], data[at + 1], data[at + 2], data[at + 3]]);
        let kind = [data[at + 4], data[at + 5], data[at + 6], data[at + 7]];
        let (header, size) = match size32 {
            // Taille sur 64 bits, à la suite du genre.
            1 if at + 16 <= end => {
                let mut wide = [0_u8; 8];
                wide.copy_from_slice(&data[at + 8..at + 16]);
                (16, usize::try_from(u64::from_be_bytes(wide)).unwrap_or(usize::MAX))
            }
            1 => break,
            // Jusqu'à la fin de l'étendue.
            0 => (8, end - at),
            size => (8, size as usize),
        };
        let Some(next) = at.checked_add(size).filter(|next| *next <= end && size >= header) else {
            break;
        };
        found.push(BoxSpan {
            kind,
            start: at + header,
            end: next,
        });
        at = next;
    }
    found
}

pub(crate) fn child(data: &[u8], parent: &BoxSpan, kind: &[u8; 4]) -> Option<BoxSpan> {
    boxes(data, parent.start, parent.end)
        .into_iter()
        .find(|found| &found.kind == kind)
}

fn u32_at(data: &[u8], at: usize) -> Option<u32> {
    let bytes = data.get(at..at + 4)?;
    Some(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

fn u64_at(data: &[u8], at: usize) -> Option<u64> {
    let mut wide = [0_u8; 8];
    wide.copy_from_slice(data.get(at..at + 8)?);
    Some(u64::from_be_bytes(wide))
}

/// La piste vidéo d'un segment d'initialisation : son numéro et son échelle
/// de temps (unités par seconde).
pub fn video_track(init: &[u8]) -> Option<(u32, u32)> {
    let moov = boxes(init, 0, init.len())
        .into_iter()
        .find(|found| &found.kind == b"moov")?;
    for trak in boxes(init, moov.start, moov.end)
        .into_iter()
        .filter(|found| &found.kind == b"trak")
    {
        let tkhd = child(init, &trak, b"tkhd")?;
        let mdia = child(init, &trak, b"mdia")?;
        let hdlr = child(init, &mdia, b"hdlr")?;
        // Version et drapeaux (4), `pre_defined` (4), puis le genre de la piste.
        if init.get(hdlr.start + 8..hdlr.start + 12) != Some(b"vide".as_slice()) {
            continue;
        }
        let mdhd = child(init, &mdia, b"mdhd")?;
        // Version 1 : dates sur 64 bits, donc champs décalés de 8 octets.
        let wide = |span: &BoxSpan| if init.get(span.start) == Some(&1) { 8 } else { 0 };
        let track_id = u32_at(init, tkhd.start + 12 + wide(&tkhd))?;
        let timescale = u32_at(init, mdhd.start + 12 + wide(&mdhd))?;
        return (timescale > 0).then_some((track_id, timescale));
    }
    None
}

/// L'heure de départ (en unités de la piste) du premier fragment de cette
/// piste dans un segment : son `tfdt`.
fn track_decode_time(segment: &[u8], track_id: u32) -> Option<u64> {
    for moof in boxes(segment, 0, segment.len())
        .into_iter()
        .filter(|found| &found.kind == b"moof")
    {
        for traf in boxes(segment, moof.start, moof.end)
            .into_iter()
            .filter(|found| &found.kind == b"traf")
        {
            let tfhd = child(segment, &traf, b"tfhd")?;
            if u32_at(segment, tfhd.start + 4)? != track_id {
                continue;
            }
            let tfdt = child(segment, &traf, b"tfdt")?;
            return match segment.get(tfdt.start)? {
                1 => u64_at(segment, tfdt.start + 4),
                _ => u32_at(segment, tfdt.start + 4).map(u64::from),
            };
        }
    }
    None
}

/// L'heure, en secondes, à laquelle la vidéo d'un segment commence ; `None`
/// si l'un des deux ne se lit pas (on ne suppose alors rien).
pub fn video_start_seconds(init: &[u8], segment: &[u8]) -> Option<f64> {
    let (track_id, timescale) = video_track(init)?;
    let decode_time = track_decode_time(segment, track_id)?;
    Some(decode_time as f64 / f64::from(timescale))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    /// Une pièce enregistrée sur un vrai Jellyfin 10.11.11 (`core/contract/`).
    fn recorded(name: &str) -> Vec<u8> {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../contract/jellyfin/offline")
            .join(name);
        std::fs::read(&path)
            .unwrap_or_else(|error| panic!("pièce enregistrée illisible ({}) : {error}", path.display()))
    }

    #[test]
    fn the_video_track_and_its_timescale_are_read_from_a_real_init_segment() {
        assert_eq!(video_track(&recorded("init.mp4.bin")), Some((1, 12_288)));
    }

    #[test]
    fn a_first_run_segment_starts_on_time_and_a_restarted_one_a_second_early() {
        let init = recorded("init.mp4.bin");
        // Segment 2 du premier transcodage : 2 × 3 s.
        assert_eq!(
            video_start_seconds(&init, &recorded("segment-2-first-run.head.bin")),
            Some(6.0)
        );
        // Segment 3 d'un transcodage RELANCÉ : 8,0 s, là où la liste dit 9,0.
        assert_eq!(
            video_start_seconds(&init, &recorded("segment-3-restarted.head.bin")),
            Some(8.0)
        );
    }

    #[test]
    fn truncated_or_foreign_bytes_are_never_read_past_their_end() {
        let init = recorded("init.mp4.bin");
        let segment = recorded("segment-2-first-run.head.bin");
        for cut in [0, 7, 8, 40, 200, segment.len() - 1] {
            // Jamais de panique ; au pire, rien.
            let _ = video_start_seconds(&init, &segment[..cut]);
            let _ = video_start_seconds(&init[..cut.min(init.len())], &segment);
        }
        assert_eq!(video_start_seconds(&init, b"<html>pas un segment</html>"), None);
        assert_eq!(video_start_seconds(b"", &segment), None);
        // Une taille de boîte qui déborde : la lecture s'arrête.
        assert_eq!(
            video_start_seconds(&init, &[0xFF, 0xFF, 0xFF, 0xFF, b'm', b'o', b'o', b'f', 0, 0]),
            None
        );
    }
}
