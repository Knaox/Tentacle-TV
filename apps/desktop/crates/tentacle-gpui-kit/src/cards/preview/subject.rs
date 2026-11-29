//! DE QUOI une carte montre la bande-annonce — `trailerPreviewSubjectOfItem` de la référence
//! (`packages/shared/src/trailers/preview/previewSubject.ts`) : un film, une série, une saison,
//! un ÉPISODE se demandent PAR EUX-MÊMES — le serveur suit son catalogue, la saison de l'épisode
//! d'abord, puis le repli. Jamais la série d'un épisode : « Là où vous en étiez » montrerait la
//! bande-annonce de la première saison (D-11). Une collection, un album, une piste : rien.
use tentacle_client::CardModel;

/// L'identifiant à demander au serveur ; `None` : la carte n'a pas d'aperçu.
pub fn preview_subject(item_type: &str, item_id: &str) -> Option<String> {
    if item_id.is_empty() {
        return None;
    }
    matches!(item_type, "Movie" | "Series" | "Season" | "Episode").then(|| item_id.to_owned())
}

/// Le sujet de l'aperçu d'une carte.
pub fn of_card(model: &CardModel) -> Option<String> {
    preview_subject(&model.item.r#type, &model.item.id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_episode_asks_for_itself_never_for_its_series() {
        assert_eq!(preview_subject("Episode", "ep1").as_deref(), Some("ep1"));
        assert_eq!(preview_subject("Season", "s2").as_deref(), Some("s2"));
        assert_eq!(preview_subject("Movie", "m").as_deref(), Some("m"));
        assert_eq!(preview_subject("Series", "se").as_deref(), Some("se"));
    }

    #[test]
    fn a_collection_or_music_has_no_preview() {
        for kind in ["BoxSet", "MusicAlbum", "Audio", "Playlist", ""] {
            assert_eq!(preview_subject(kind, "x"), None, "{kind}");
        }
        assert_eq!(preview_subject("Movie", ""), None);
    }
}
