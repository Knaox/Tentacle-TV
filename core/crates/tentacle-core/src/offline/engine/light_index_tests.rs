//! Des MP4 construits boîte par boîte, et un vrai début de fichier fragmenté de Jellyfin.

use super::super::testing::{MemoryFiles, recorded};
use super::*;

const FILM: &str = "/racine/film.mp4";

/// Une boîte et son contenu.
fn wrap(kind: &[u8; 4], inside: &[u8]) -> Vec<u8> {
    let size = u32::try_from(inside.len() + 8).expect("une petite boîte");
    [&size.to_be_bytes(), kind.as_slice(), inside].concat()
}

/// Un `hvcC` qui porte ces jeux de paramètres.
fn hvcc(kinds: &[u8]) -> Vec<u8> {
    let mut inside = vec![0; 22];
    inside.push(u8::try_from(kinds.len()).expect("peu de jeux"));
    for kind in kinds {
        inside.extend([0x80 | kind, 0, 1, 0, 3, 7, 7, 7]);
    }
    wrap(b"hvcC", &inside)
}

fn track(handler: &[u8; 4], entry: Option<Vec<u8>>) -> Vec<u8> {
    let hdlr = wrap(b"hdlr", &[&[0; 8], handler.as_slice(), &[0; 12]].concat());
    let samples = entry.map(|entry| wrap(b"stsd", &[&[0, 0, 0, 0, 0, 0, 0, 1], entry.as_slice()].concat()));
    let table = wrap(b"minf", &wrap(b"stbl", &samples.unwrap_or_default()));
    wrap(b"trak", &wrap(b"mdia", &[hdlr, table].concat()))
}

fn hevc(tag: &[u8; 4], kinds: &[u8]) -> Vec<u8> {
    let entry = [vec![0; VISUAL_ENTRY_BYTES], hvcc(kinds)].concat();
    track(b"vide", Some(wrap(tag, &entry)))
}

fn film(inside: &[Vec<u8>]) -> Vec<u8> {
    let start = wrap(b"ftyp", b"isom");
    [start, wrap(b"moov", &inside.concat()), wrap(b"mdat", b"des images")].concat()
}

/// Un fichier que la plateforme doit remuxer, avec sa piste audio.
pub(crate) fn fragmented() -> Vec<u8> {
    film(&[track(b"vide", None), track(b"soun", None), wrap(b"mvex", b"")])
}

/// Un fichier qui se lit tel quel ; `sound` : avec sa piste audio.
pub(crate) fn whole(sound: bool) -> Vec<u8> {
    let sound = if sound { track(b"soun", None) } else { Vec::new() };
    film(&[hevc(b"hev1", &[32, 33, 34]), sound])
}

fn on_disk(bytes: &[u8]) -> MemoryFiles {
    let files = MemoryFiles::default();
    files.write_bytes(FILM, bytes).expect("écrit");
    files
}

fn tag_of(files: &MemoryFiles) -> String {
    let text = files.text(FILM).expect("un film");
    let found = ["hev1", "hvc1"].into_iter().find(|tag| text.contains(tag));
    found.unwrap_or("aucun").to_owned()
}

#[test]
fn an_index_is_missing_in_pieces_or_whole() {
    assert_eq!(read(&on_disk(&fragmented()), FILM), LightIndex::Fragmented);
    assert_eq!(read(&on_disk(&whole(true)), FILM), LightIndex::Whole);
    // Le début d'un vrai transcodage de Jellyfin.
    assert_eq!(read(&on_disk(&recorded("init.mp4.bin")), FILM), LightIndex::Fragmented);
    // Coupé avant son index, ou au milieu de lui ; pas un MP4 ; pas là.
    let cut = whole(true);
    for bytes in [&cut[..12], &cut[..40], b"<html>refus</html>".as_slice(), b""] {
        assert_eq!(read(&on_disk(bytes), FILM), LightIndex::Missing);
    }
    assert_eq!(read(&MemoryFiles::default(), FILM), LightIndex::Missing);
}

#[test]
fn four_bytes_are_renamed_in_place_when_the_parameters_are_there() {
    let files = on_disk(&whole(true));
    assert!(promote_hevc(&files, FILM));
    assert_eq!(tag_of(&files), "hvc1");
    let (before, after) = (whole(true), files.read_bytes(FILM).expect("lu"));
    assert_eq!(
        before.iter().zip(&after).filter(|(a, b)| a != b).count(),
        2,
        "« ev » devient « vc »"
    );
    // Déjà fait : rien ne change plus. Sans PPS hors bande, `hvc1` mentirait : on n'y touche pas.
    assert!(!promote_hevc(&files, FILM));
    let partial = on_disk(&film(&[hevc(b"hev1", &[32, 33])]));
    assert!(!promote_hevc(&partial, FILM));
    assert_eq!(tag_of(&partial), "hev1");
}

#[test]
fn a_remuxed_file_takes_the_place_of_the_other_only_once_judged() {
    let remuxed = remuxed_path(FILM);
    let judged = |written: Option<Vec<u8>>| {
        let files = on_disk(&fragmented());
        if let Some(written) = written {
            files.write_bytes(&remuxed, &written).expect("remuxé");
        }
        let verdict = adopt_remuxed(&files, FILM);
        assert!(!files.exists(&remuxed), "rien ne traîne");
        (verdict, files)
    };
    let (verdict, files) = judged(Some(whole(true)));
    assert_eq!((verdict, tag_of(&files)), (FinalizeVerdict::Ok, "hvc1".to_owned()));
    // Muet, coupé, absent : l'original reste.
    for (written, wanted) in [
        (Some(whole(false)), FinalizeVerdict::NoAudio),
        (Some(b"coupe".to_vec()), FinalizeVerdict::Failed),
        (None, FinalizeVerdict::Failed),
    ] {
        let (verdict, files) = judged(written);
        assert_eq!(verdict, wanted);
        assert_eq!(files.read_bytes(FILM).expect("lu"), fragmented());
    }
}
