//! CE QU'IL FAUT SAVOIR avant de garder, en phrases, version par version ; et les titres d'une série rangés par saison. PUR.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::sheet::{OfflineKeepNotes, OfflineKeepTitle};
use crate::offline::shelf::words::{OfflinePhrase, OfflinePhraseValue, phrase};

/// Quand une phrase vaut, selon ce qui est choisi dans la feuille.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum OfflineKeepHintWhen {
    Always,
    /// Elle nomme la piste audio : celle qui est choisie prend la place de `track`.
    Audio,
    /// Tant qu'aucun sous-titre en image n'est incrusté.
    Unburnt,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct OfflineKeepHint {
    /// Pour un Allégé, sinon pour l'original.
    pub light: bool,
    pub when: OfflineKeepHintWhen,
    pub phrase: OfflinePhrase,
}

/// Une saison à cocher.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineKeepSeason {
    pub key: String,
    pub name: OfflinePhraseValue,
    pub item_ids: Vec<String>,
}

/// Les phrases de la feuille, dans leur ordre.
pub(super) fn hints(notes: &OfflineKeepNotes, image_subtitles: bool) -> Vec<OfflineKeepHint> {
    let light = |when, phrase| OfflineKeepHint {
        light: true,
        when,
        phrase,
    };
    let unplayable = notes.unplayable_audio.iter().map(|track| OfflineKeepHint {
        light: false,
        when: OfflineKeepHintWhen::Always,
        phrase: phrase("offline:audioUnplayableWarning").text("track", track.clone()),
    });
    let kept = notes.light_audio.clone().unwrap_or_default();
    let mut out: Vec<OfflineKeepHint> = unplayable.collect();
    if notes.light_only {
        out.push(light(OfflineKeepHintWhen::Always, phrase("offline:lightOnlyHint")));
    }
    out.push(light(
        OfflineKeepHintWhen::Audio,
        phrase("offline:audioKeptHint").text("track", kept),
    ));
    if image_subtitles {
        out.push(light(OfflineKeepHintWhen::Unburnt, phrase("offline:imageSubsHint")));
    }
    if notes.dolby_vision {
        out.push(light(
            OfflineKeepHintWhen::Always,
            phrase("offline:dolbyVisionColorsHint"),
        ));
    }
    out
}

/// Saison par saison, dans l'ordre où elles se présentent ; les épisodes spéciaux ferment la marche.
pub(super) fn seasons(titles: &[OfflineKeepTitle]) -> Vec<OfflineKeepSeason> {
    let mut out: Vec<OfflineKeepSeason> = Vec::new();
    for title in titles {
        let key = title.season.map(|season| season.to_string()).unwrap_or_default();
        if let Some(season) = out.iter_mut().find(|season| season.key == key) {
            season.item_ids.push(title.item_id.clone());
            continue;
        }
        let name = match title.season {
            Some(0) => OfflinePhraseValue::Phrase(phrase("offline:seasonSpecials")),
            Some(number) => OfflinePhraseValue::Phrase(phrase("offline:seasonNumber").number("number", number)),
            None => OfflinePhraseValue::Text(title.season_name.clone().unwrap_or_default()),
        };
        out.push(OfflineKeepSeason {
            key,
            name,
            item_ids: vec![title.item_id.clone()],
        });
    }
    out.sort_by_key(|season| season.key == "0");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn title(item_id: &str, season: Option<i64>) -> OfflineKeepTitle {
        OfflineKeepTitle {
            item_id: item_id.to_owned(),
            name: item_id.to_owned(),
            season,
            season_name: season.is_none().then(|| "Hors saison".to_owned()),
            episode: Some(1),
            taken: false,
        }
    }

    #[test]
    fn seasons_keep_their_order_and_specials_close_the_list() {
        let titles = [
            title("a", Some(0)),
            title("b", Some(1)),
            title("c", Some(1)),
            title("d", None),
        ];
        let found = seasons(&titles);
        let keys: Vec<(&str, usize)> = (found.iter())
            .map(|season| (season.key.as_str(), season.item_ids.len()))
            .collect();
        assert_eq!(keys, [("1", 2), ("", 1), ("0", 1)]);
        assert_eq!(found[1].name, OfflinePhraseValue::Text("Hors saison".into()));
    }

    #[test]
    fn each_version_says_what_it_loses() {
        let notes = OfflineKeepNotes {
            unplayable_audio: vec!["DTS".into()],
            light_only: true,
            light_audio: Some("Anglais".into()),
            dolby_vision: true,
        };
        let said = |light: bool| -> Vec<String> {
            let kept = hints(&notes, true).into_iter().filter(|hint| hint.light == light);
            kept.map(|hint| hint.phrase.key.replace("offline:", "")).collect()
        };
        assert_eq!(said(false), ["audioUnplayableWarning"]);
        assert_eq!(
            said(true),
            [
                "lightOnlyHint",
                "audioKeptHint",
                "imageSubsHint",
                "dolbyVisionColorsHint"
            ]
        );
        assert_eq!(
            hints(&OfflineKeepNotes::default(), false).len(),
            1,
            "la piste gardée, si on la connaît"
        );
    }
}
