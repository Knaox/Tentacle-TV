//! LE TITRE d'une case d'extension — son `subject` (« movie:603 », « tv:1399 », contrat des vues,
//! `docs/EXTENSIONS-VUES.md` § 3) : un titre TMDB, souvent hors bibliothèque, dont l'app joue la
//! bande-annonce. La clé se lit comme le serveur la lit (`previewTmdbIdOf` : `^[1-9]\d{0,9}$`) ;
//! illisible, la case n'a pas d'aperçu (jamais une demande que le serveur refuserait).
use tentacle_client::TrailerPreviewMediaType;

/// Un titre TMDB.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TitleRef {
    pub tmdb_id: f64,
    pub media_type: TrailerPreviewMediaType,
}

impl TitleRef {
    /// La clé du titre dans la mémoire des réponses (`CardShared`), celle du `subject` :
    /// « movie:603 ». Jamais celle d'un titre Jellyfin (32 chiffres hexadécimaux, sans « : »).
    pub fn key(&self) -> String {
        let kind = match self.media_type {
            TrailerPreviewMediaType::Movie => "movie",
            TrailerPreviewMediaType::Tv => "tv",
        };
        format!("{kind}:{}", self.tmdb_id as u64)
    }

    /// Une série (« Série » dans les faits de la mini-carte), sinon un film.
    pub fn is_series(&self) -> bool {
        self.media_type == TrailerPreviewMediaType::Tv
    }
}

/// Le titre d'un `subject` ; `None` : la case n'a pas d'aperçu.
pub fn title_of(subject: &str) -> Option<TitleRef> {
    let (kind, id) = subject.split_once(':')?;
    let media_type = match kind {
        "movie" => TrailerPreviewMediaType::Movie,
        "tv" => TrailerPreviewMediaType::Tv,
        _ => return None,
    };
    let readable = (1..=10).contains(&id.len()) && !id.starts_with('0') && id.bytes().all(|byte| byte.is_ascii_digit());
    readable.then(|| TitleRef {
        tmdb_id: id.parse::<u64>().unwrap_or_default() as f64,
        media_type,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_movie_and_a_series_are_read_from_their_subject() {
        let movie = title_of("movie:603").unwrap();
        assert_eq!(
            (movie.tmdb_id, movie.media_type),
            (603.0, TrailerPreviewMediaType::Movie)
        );
        assert_eq!(movie.key(), "movie:603");
        assert!(!movie.is_series());
        let series = title_of("tv:1399").unwrap();
        assert_eq!(
            (series.tmdb_id, series.media_type),
            (1399.0, TrailerPreviewMediaType::Tv)
        );
        assert_eq!(series.key(), "tv:1399");
        assert!(series.is_series());
        assert_eq!(title_of("tv:9999999999").unwrap().key(), "tv:9999999999");
    }

    #[test]
    fn an_unreadable_subject_has_no_preview() {
        for subject in [
            "",
            "603",
            "movie:",
            "movie:0",
            "movie:0603",
            "movie:6.3",
            "movie:-3",
            "movie:12345678901",
            "person:31",
            "collection:10",
            "Movie:603",
            "movie: 603",
            "tv:1399:episode",
        ] {
            assert_eq!(title_of(subject), None, "{subject}");
        }
    }
}
