//! LES FILTRES POSÉS, un par pastille : on la touche, il s'en va. Ni le tri, ni la recherche. Un genre, une plateforme, une
//! langue ne sont ici que leur identifiant : l'écran en a déjà le nom. PUR.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::browse::{BrowseGesture, BrowseState};
use crate::library::search::search_labels::SearchText;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum PosedKind {
    Status,
    Genre,
    Platform,
    Years,
    Rating,
    Favorite,
    Audio,
    Subtitles,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct PosedFilter {
    pub kind: PosedKind,
    /// Le genre, la plateforme, la langue, la note.
    pub id: Option<String>,
    /// Ce qui s'écrit, quand cela ne dépend pas d'un nom de l'écran.
    pub label: Option<SearchText>,
    /// Le geste qui le retire.
    pub remove: BrowseGesture,
}

/// « 1927 – 2022 », « … – 1980 », « 1999 ».
fn years(from: Option<i64>, to: Option<i64>) -> String {
    let word = |year: Option<i64>| year.map_or_else(|| "…".to_owned(), |year| year.to_string());
    if from == to {
        word(from)
    } else {
        format!("{} – {}", word(from), word(to))
    }
}

pub fn posed(state: &BrowseState) -> Vec<PosedFilter> {
    use BrowseGesture as G;
    use PosedKind as K;
    let mut posed: Vec<PosedFilter> = Vec::new();
    let mut add = |kind, id: Option<String>, label: Option<SearchText>, remove| {
        posed.push(PosedFilter {
            kind,
            id,
            label,
            remove,
        });
    };
    let key = |key: &str| Some(SearchText::key(key, &[]));
    let filled = |text: &Option<String>| text.clone().filter(|text| !text.is_empty());
    if let Some(status) = filled(&state.status_filter) {
        let word = if status == "IsResumable" {
            "common:inProgress"
        } else {
            "common:unwatched"
        };
        add(K::Status, None, key(word), G::SetStatusFilter { value: None });
    }
    for id in &state.genre_ids {
        add(K::Genre, Some(id.clone()), None, G::ToggleGenre { id: id.clone() });
    }
    for id in &state.platform_ids {
        add(K::Platform, Some(id.to_string()), None, G::TogglePlatform { id: *id });
    }
    if state.year_from.is_some() || state.year_to.is_some() {
        let label = SearchText::text(years(state.year_from, state.year_to));
        add(K::Years, None, Some(label), G::ClearYears);
    }
    if let Some(rating) = state.rating_min {
        add(K::Rating, Some(rating.to_string()), None, G::ClearRating);
    }
    if state.is_favorite {
        add(
            K::Favorite,
            None,
            key("common:favorites"),
            G::SetIsFavorite { value: false },
        );
    }
    if let Some(lang) = filled(&state.audio_lang) {
        add(K::Audio, Some(lang), None, G::SetAudioLang { value: None });
    }
    if let Some(lang) = filled(&state.subtitle_lang) {
        add(K::Subtitles, Some(lang), None, G::SetSubtitleLang { value: None });
    }
    posed
}

#[cfg(test)]
mod tests {
    use super::super::browse::apply;
    use super::*;

    #[test]
    fn each_filter_has_its_chip_and_touching_them_all_leaves_none() {
        let state = BrowseState {
            search: "matrix".to_owned(),
            genre_ids: vec!["g1".to_owned(), "g2".to_owned()],
            platform_ids: vec![8],
            year_from: Some(1980),
            rating_min: Some(7.5),
            status_filter: Some("IsResumable".to_owned()),
            is_favorite: true,
            audio_lang: Some("fre".to_owned()),
            ..BrowseState::default()
        };
        let chips = posed(&state);
        assert_eq!(chips.len(), 8);
        let words = |kind| {
            chips
                .iter()
                .find(|chip| chip.kind == kind)
                .map(|chip| (chip.id.clone(), chip.label.clone()))
        };
        assert_eq!(
            words(PosedKind::Years),
            Some((None, Some(SearchText::text("1980 – …"))))
        );
        assert_eq!(words(PosedKind::Rating), Some((Some("7.5".to_owned()), None)));
        let bare = chips.into_iter().fold(state, |state, chip| apply(&state, chip.remove));
        assert!(posed(&bare).is_empty());
        assert_eq!(bare.search, "matrix", "la recherche n'est pas un filtre");
        assert_eq!(years(Some(1999), Some(1999)), "1999");
    }
}
