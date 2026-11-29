//! Les pistes du lecteur natif — les cas de `mpvTrackMapping.test.ts`, puis les décisions de
//! `useMpvTrackSync.ts`. Le rang positionnel relie une piste Jellyfin à un `sid` / `aid` de
//! mpv : s'il se décale, on pose la mauvaise piste.

use crate::playback::tracks::native::{
    AudioSwitch, NativeSubFormat, NativeTrack, SourceTrack, SubtitleSwitch, audio_switch, find_native_track,
    is_bitmap_subtitle, lang_match, native_sub_url, open_tracks, subtitle_switch,
};

fn source(index: f64, lang: Option<&str>, external: bool, codec: Option<&str>) -> SourceTrack {
    SourceTrack {
        index,
        lang: lang.map(str::to_owned),
        external,
        codec: codec.map(str::to_owned),
    }
}

fn internal(index: f64, lang: Option<&str>) -> SourceTrack {
    source(index, lang, false, Some("subrip"))
}

fn native(tracks: &[(&str, Option<&str>)]) -> Vec<NativeTrack> {
    tracks
        .iter()
        .map(|(id, lang)| NativeTrack {
            id: (*id).to_owned(),
            lang: lang.map(str::to_owned),
        })
        .collect()
}

fn fre_eng() -> Vec<NativeTrack> {
    native(&[("1", Some("fre")), ("2", Some("eng"))])
}

#[test]
fn an_external_track_does_not_shift_the_rank_of_the_internal_ones() {
    // Jellyfin : [0 fre INTERNE, 1 fre EXTERNE, 2 eng INTERNE] ; mpv ne voit que les internes.
    let jf = [
        internal(0.0, Some("fre")),
        source(1.0, Some("fre"), true, Some("subrip")),
        internal(2.0, Some("eng")),
    ];
    assert_eq!(find_native_track(2.0, &jf, &fre_eng()).as_deref(), Some("2"));
    // Une externe demandée n'est pas dans la liste du lecteur : l'appelant la charge à part.
    assert_eq!(find_native_track(1.0, &jf, &fre_eng()), None);
}

#[test]
fn language_first_then_rank() {
    let jf = [internal(0.0, Some("fre")), internal(1.0, Some("eng"))];
    assert_eq!(find_native_track(0.0, &jf, &fre_eng()).as_deref(), Some("1"));
    assert_eq!(find_native_track(1.0, &jf, &fre_eng()).as_deref(), Some("2"));
    // Deux pistes de même langue se distinguent par leur ordre.
    let two_fre = native(&[("1", Some("fre")), ("2", Some("fre"))]);
    let jf = [internal(0.0, Some("fre")), internal(1.0, Some("fre"))];
    assert_eq!(find_native_track(1.0, &jf, &two_fre).as_deref(), Some("2"));
    // Langue inconnue : le rang.
    let jf = [internal(0.0, None), internal(1.0, None)];
    assert_eq!(find_native_track(1.0, &jf, &fre_eng()).as_deref(), Some("2"));
    // Langue absente du lecteur : le rang aussi ; au-delà de sa liste : rien.
    let jf = [
        internal(0.0, Some("jpn")),
        internal(1.0, Some("kor")),
        internal(2.0, Some("ita")),
    ];
    assert_eq!(find_native_track(1.0, &jf, &fre_eng()).as_deref(), Some("2"));
    assert_eq!(find_native_track(2.0, &jf, &fre_eng()), None);
}

#[test]
fn every_iso_639_variant_of_a_language_matches() {
    assert!(lang_match(Some("fr"), Some("fra")));
    assert!(lang_match(Some("fre"), Some("fra")));
    assert!(lang_match(Some("ger"), Some("deu")));
    assert!(!lang_match(Some("fre"), Some("eng")));
    assert!(
        lang_match(Some("xx"), Some("xx")),
        "un code hors table se compare tel quel"
    );
    assert!(!lang_match(None, Some("fra")));
    assert!(!lang_match(Some(""), Some("")));
}

#[test]
fn the_subtitle_address_asks_for_a_format_the_player_renders() {
    assert_eq!(
        native_sub_url("https://x/Subtitles/3/Stream.vtt?api_key=k", Some("srt")),
        "https://x/Subtitles/3/Stream.srt?api_key=k"
    );
    assert_eq!(
        native_sub_url("https://x/Subtitles/3/Stream.vtt", Some("ASS")),
        "https://x/Subtitles/3/Stream.ass"
    );
    assert_eq!(
        native_sub_url("https://x/Subtitles/3/Stream.vtt", Some("ssa")),
        "https://x/Subtitles/3/Stream.ass"
    );
    assert_eq!(
        native_sub_url("https://x/Subtitles/3/Stream.vtt", Some("mov_text")),
        "https://x/Subtitles/3/Stream.srt"
    );
    assert!(is_bitmap_subtitle(Some("PGSSUB")) && is_bitmap_subtitle(Some("hdmv_pgs_subtitle")));
    assert!(!is_bitmap_subtitle(Some("subrip")) && !is_bitmap_subtitle(None));
}

#[test]
fn audio_switches_in_the_player_on_direct_play_and_renegotiates_otherwise() {
    let jf = [internal(1.0, Some("fre")), internal(2.0, Some("jpn"))];
    let listed = native(&[("1", Some("fra")), ("2", Some("jpn"))]);
    assert_eq!(
        audio_switch(true, 2.0, &jf, &listed),
        AudioSwitch::Native { id: "2".into() }
    );
    // La liste du lecteur n'est pas encore connue : le rang seul (les `aid` de mpv partent de 1).
    assert_eq!(
        audio_switch(true, 2.0, &jf, &[]),
        AudioSwitch::Native { id: "2".into() }
    );
    assert_eq!(
        audio_switch(true, 1.0, &jf, &[]),
        AudioSwitch::Native { id: "1".into() }
    );
    // Un flux transcodé ne porte qu'une piste : il se renégocie.
    assert_eq!(audio_switch(false, 2.0, &jf, &listed), AudioSwitch::Renegotiate);
    assert_eq!(
        audio_switch(true, 9.0, &jf, &[]),
        AudioSwitch::Renegotiate,
        "piste inconnue du titre"
    );
}

#[test]
fn a_subtitle_is_native_when_the_file_carries_it_and_a_side_file_otherwise() {
    let jf = [
        source(2.0, Some("fre"), false, Some("ass")),
        source(3.0, Some("eng"), false, Some("pgssub")),
        source(4.0, Some("eng"), true, Some("subrip")),
    ];
    let listed = native(&[("1", Some("fre")), ("2", Some("eng"))]);
    let external = |index, format| SubtitleSwitch::External { index, format };
    assert_eq!(subtitle_switch(true, None, &jf, &listed, true), SubtitleSwitch::Off);
    // Lecture directe : la piste du fichier — image comprise, mpv la lit lui-même.
    assert_eq!(
        subtitle_switch(true, Some(2.0), &jf, &listed, true),
        SubtitleSwitch::Native { id: "1".into() }
    );
    assert_eq!(
        subtitle_switch(true, Some(3.0), &jf, &listed, true),
        SubtitleSwitch::Native { id: "2".into() }
    );
    // Un fichier à part chez Jellyfin : chargé au format natif, jamais confondu avec une interne.
    assert_eq!(
        subtitle_switch(true, Some(4.0), &jf, &listed, true),
        external(4.0, NativeSubFormat::Srt)
    );
    // La liste du lecteur n'est pas encore là : on attend, on ne charge rien pour rien.
    assert_eq!(subtitle_switch(true, Some(2.0), &jf, &[], false), SubtitleSwitch::Wait);
    // Une image que le lecteur ne liste pas : Jellyfin ne sait pas la rendre en texte.
    assert_eq!(subtitle_switch(true, Some(3.0), &jf, &[], true), SubtitleSwitch::Wait);
    // Flux transcodé : toujours le fichier à part au format natif ; une image s'incruste.
    assert_eq!(
        subtitle_switch(false, Some(2.0), &jf, &listed, true),
        external(2.0, NativeSubFormat::Ass)
    );
    assert_eq!(
        subtitle_switch(false, Some(3.0), &jf, &listed, true),
        SubtitleSwitch::BurnIn { index: 3.0 }
    );
    assert_eq!(
        subtitle_switch(true, Some(9.0), &jf, &listed, true),
        SubtitleSwitch::Wait,
        "piste inconnue du titre"
    );
}

#[test]
fn the_opening_poses_its_tracks_by_rank_before_the_player_lists_them() {
    let audio = [internal(1.0, Some("fre")), internal(2.0, Some("jpn"))];
    let subtitles = [
        source(3.0, Some("fre"), true, Some("subrip")),
        source(4.0, Some("fre"), false, Some("ass")),
        source(5.0, Some("eng"), false, Some("pgssub")),
    ];
    // Lecture directe : le rang parmi les pistes INTERNES (la 4 est la première du fichier).
    let direct = open_tracks(true, Some(2.0), Some(4.0), &audio, &subtitles);
    assert_eq!(direct.audio.as_deref(), Some("2"));
    assert_eq!(direct.subtitle, SubtitleSwitch::Native { id: "1".into() });
    assert_eq!(
        open_tracks(true, Some(1.0), Some(5.0), &audio, &subtitles).subtitle,
        SubtitleSwitch::Native { id: "2".into() },
        "une image du fichier : mpv la lit lui-même"
    );
    // Un fichier à part chez Jellyfin : chargé au format natif.
    assert_eq!(
        open_tracks(true, None, Some(3.0), &audio, &subtitles),
        super::super::native::NativeOpenTracks {
            audio: None,
            subtitle: SubtitleSwitch::External {
                index: 3.0,
                format: NativeSubFormat::Srt
            },
        }
    );
    // Transcodage : une seule piste audio dans le flux, le texte à part, l'image incrustée.
    let transcoded = open_tracks(false, Some(2.0), Some(4.0), &audio, &subtitles);
    assert_eq!(transcoded.audio.as_deref(), Some("1"));
    assert_eq!(
        transcoded.subtitle,
        SubtitleSwitch::External {
            index: 4.0,
            format: NativeSubFormat::Ass
        }
    );
    assert_eq!(
        open_tracks(false, None, Some(5.0), &audio, &subtitles).subtitle,
        SubtitleSwitch::BurnIn { index: 5.0 }
    );
    assert_eq!(
        open_tracks(false, None, None, &audio, &subtitles).subtitle,
        SubtitleSwitch::Off
    );
}
