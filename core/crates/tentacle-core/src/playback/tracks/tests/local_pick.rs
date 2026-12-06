//! Les pistes d'un fichier gardé d'après la préférence : les pistes du fichier, puis les
//! sous-titres gardés à côté, par la règle de toute ouverture.

use crate::playback::tracks::{
    LocalSubtitlePick, LocalTrack, LocalTrackPick, TrackLibraryPreference, local_track_pick,
};

fn track(id: &str, lang: &str, forced: bool, default: bool) -> LocalTrack {
    LocalTrack {
        id: id.to_owned(),
        lang: Some(lang.to_owned()),
        title: None,
        forced,
        default,
    }
}

fn pref(audio: Option<&str>, subtitle: Option<&str>, mode: &str) -> TrackLibraryPreference {
    TrackLibraryPreference {
        id: None,
        jellyfin_user_id: String::new(),
        library_id: String::new(),
        audio_lang: audio.map(str::to_owned),
        subtitle_lang: subtitle.map(str::to_owned),
        subtitle_mode: Some(mode.to_owned()),
    }
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|name| (*name).to_owned()).collect()
}

#[test]
fn la_langue_audio_et_les_sous_titres_gardes_a_cote() {
    let audio = [track("1", "eng", false, true), track("2", "jpn", false, false)];
    let embedded = [track("1", "eng", false, false)];
    let side_cars = names(&["3-fre.srt", "4-fre-forced.srt"]);
    let pick = local_track_pick(
        Some(&pref(Some("jpn"), Some("fre"), "always")),
        &audio,
        &embedded,
        &side_cars,
    );
    assert_eq!(
        pick,
        LocalTrackPick {
            audio: Some("2".into()),
            subtitle: LocalSubtitlePick::SideCar {
                file_name: "3-fre.srt".into()
            },
        }
    );
    // « Forcés seulement » : la piste forcée gardée à côté.
    let forced = local_track_pick(
        Some(&pref(Some("jpn"), Some("fre"), "forced")),
        &audio,
        &embedded,
        &side_cars,
    );
    assert_eq!(
        forced.subtitle,
        LocalSubtitlePick::SideCar {
            file_name: "4-fre-forced.srt".into()
        }
    );
}

#[test]
fn une_piste_du_fichier_passe_avant_un_side_car_de_meme_langue() {
    let audio = [track("1", "jpn", false, true)];
    // La forcée d'abord dans le fichier : « toujours » prend la complète.
    let embedded = [track("1", "fre", true, false), track("2", "fre", false, false)];
    let pick = local_track_pick(
        Some(&pref(None, Some("fra"), "always")),
        &audio,
        &embedded,
        &names(&["5-fre.srt"]),
    );
    assert_eq!(pick.subtitle, LocalSubtitlePick::Native { id: "2".into() });
    // Sans langue audio voulue : la piste par défaut du fichier.
    assert_eq!(pick.audio, Some("1".into()));
}

#[test]
fn sous_titres_desactives_ou_introuvables_aucun() {
    let audio = [track("1", "fre", false, true)];
    let embedded = [track("1", "eng", false, false)];
    let off = local_track_pick(Some(&pref(Some("fre"), Some("eng"), "none")), &audio, &embedded, &[]);
    assert_eq!(off.subtitle, LocalSubtitlePick::Off);
    let missing = local_track_pick(Some(&pref(Some("fre"), Some("ger"), "always")), &audio, &embedded, &[]);
    assert_eq!(missing.subtitle, LocalSubtitlePick::Off);
}

#[test]
fn sans_preference_le_fichier_garde_ses_pistes() {
    let audio = [track("1", "fre", false, true)];
    assert_eq!(
        local_track_pick(None, &audio, &[], &names(&["3-fre.srt"])),
        LocalTrackPick::keep()
    );
}

#[test]
fn un_side_car_au_nom_illisible_ne_casse_rien() {
    let audio = [track("1", "fre", false, true)];
    let pick = local_track_pick(
        Some(&pref(None, Some("fre"), "always")),
        &audio,
        &[],
        &names(&["sous-titres.txt", "7-fre.ass"]),
    );
    assert_eq!(
        pick.subtitle,
        LocalSubtitlePick::SideCar {
            file_name: "7-fre.ass".into()
        }
    );
}
