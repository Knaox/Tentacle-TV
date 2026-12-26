//! Les essais des pistes d'un titre gardé.

use super::super::kept::tests::source;
use super::*;

fn track(id: &str, language: &str, title: Option<&str>, file: Option<&str>) -> PlayerListedTrack {
    PlayerListedTrack {
        id: id.into(),
        language: Some(language.into()),
        title: title.map(Into::into),
        codec: Some("subrip".into()),
        file: file.map(Into::into),
        ..PlayerListedTrack::default()
    }
}

fn words() -> PlayerTrackWords {
    PlayerTrackWords {
        default: "Par défaut".into(),
        forced: "Forcé".into(),
        external: "Externe".into(),
        fallback: "Piste {{index}}".into(),
    }
}

fn line(input: OfflineLocalTrackInput) -> (String, Option<String>) {
    let line = named(0, input, "fr", &words()).line;
    line.map(|line| (line.title, line.meta)).unwrap_or_default()
}

#[test]
fn a_kept_track_is_told_like_the_servers() {
    let inside = inside(&track("1", "fre", Some("Forced"), None));
    assert_eq!(line(inside), ("Français".into(), Some("Forcé · SRT".into())));
    assert_eq!(line(beside("7-ger.srt")), ("Allemand".into(), Some("SRT".into())));
    assert_eq!(line(beside("à moi.srt")).0, "à moi.srt");
    assert_eq!(line(OfflineLocalTrackInput::default()).0, "Piste 1");
}

#[test]
fn a_subtitle_kept_beside_the_file_is_offered_before_it_is_loaded_and_only_once_after() {
    let own = track("1", "fre", None, None);
    let wanted = [
        PlayerSubtitle::Track { id: "1".into() },
        PlayerSubtitle::File { key: "local-0".into() },
        PlayerSubtitle::File { key: "local-1".into() },
    ];
    let loaded = track("2", "ger", None, Some("local-1"));
    for listed in [vec![own.clone()], vec![own, loaded]] {
        let choices: Vec<_> = subtitles(&listed, &source())
            .into_iter()
            .map(|(choice, _)| choice)
            .collect();
        assert_eq!(choices, wanted);
    }
}

#[test]
fn the_choice_of_the_preference_becomes_the_players() {
    let source = source();
    let beside = LocalSubtitlePick::SideCar {
        file_name: "7-ger.srt".into(),
    };
    assert_eq!(
        preferred_subtitle(&beside, &source),
        Some(PlayerSubtitle::File { key: "local-1".into() })
    );
    let native = LocalSubtitlePick::Native { id: "3".into() };
    assert_eq!(
        preferred_subtitle(&native, &source),
        Some(PlayerSubtitle::Track { id: "3".into() })
    );
    assert_eq!(
        preferred_subtitle(&LocalSubtitlePick::Off, &source),
        Some(PlayerSubtitle::Off)
    );
    // Rien à changer, ou un fichier qui n'est plus là : le lecteur garde son choix.
    assert_eq!(preferred_subtitle(&LocalSubtitlePick::Keep, &source), None);
    let gone = LocalSubtitlePick::SideCar {
        file_name: "9-spa.srt".into(),
    };
    assert_eq!(preferred_subtitle(&gone, &source), None);
}
