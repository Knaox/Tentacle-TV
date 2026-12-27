//! Les CHAPITRES du film (`.tl .ch`, le nom à côté du temps) : ceux que le moteur rend AVEC le titre
//! (`playback::watch::chapters`). Un chapitre sans vrai nom s'écrit « Chapitre 3 », dans la langue de l'app. PUR.

use tentacle_client::PlaybackWatchChapter;
use tentacle_gpui_kit::t;

/// Un cran plus près que ceci du précédent, ou d'un bout de la barre, ne se dessine pas (points).
const CLOSEST: f32 = 10.0;

#[derive(Clone, Debug, PartialEq)]
pub struct Chapter {
    /// Son début, en secondes.
    pub at: f64,
    /// Son vrai nom ; `None` : il n'en a pas.
    name: Option<String>,
    /// Son rang, à partir de 1.
    rank: u32,
}

impl Chapter {
    pub fn label(&self) -> String {
        match &self.name {
            Some(name) => name.clone(),
            None => t!("player:chrome.chapter", number = self.rank),
        }
    }
}

/// Les chapitres du titre, tels que le moteur les a triés.
pub fn of(chapters: &[PlaybackWatchChapter]) -> Vec<Chapter> {
    let chapter = |chapter: &PlaybackWatchChapter| Chapter {
        at: chapter.at_seconds,
        name: chapter.name.clone(),
        rank: chapter.rank,
    };
    chapters.iter().map(chapter).collect()
}

/// Le chapitre où l'on est à `seconds`.
pub fn at(chapters: &[Chapter], seconds: f64) -> Option<&Chapter> {
    chapters.iter().rev().find(|chapter| chapter.at <= seconds + 0.05)
}

/// Les coupures (0 à 1) sur une barre large de `width` : ni au début, ni à la fin, ni l'un sur
/// l'autre.
pub fn notches(chapters: &[Chapter], duration: f64, width: f32) -> Vec<f32> {
    if duration <= 0.0 || width <= 0.0 {
        return Vec::new();
    }
    let gap = CLOSEST / width;
    let mut kept: Vec<f32> = Vec::new();
    for chapter in chapters {
        let at = (chapter.at / duration) as f32;
        let last = kept.last().copied().unwrap_or(0.0);
        if at - last >= gap && at <= 1.0 - gap {
            kept.push(at);
        }
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    fn film(chapters: &[(f64, &str)]) -> Vec<Chapter> {
        let ranks = 1_u32..;
        let list: Vec<_> = chapters
            .iter()
            .zip(ranks)
            .map(|((at, name), rank)| PlaybackWatchChapter {
                at_seconds: *at,
                name: Some((*name).to_owned()),
                rank,
            })
            .collect();
        of(&list)
    }

    #[test]
    fn the_chapter_follows_the_position() {
        let list = film(&[(0.0, "A"), (300.0, "B"), (600.0, "C")]);
        assert_eq!(at(&list, 0.0).map(Chapter::label).as_deref(), Some("A"));
        assert_eq!(at(&list, 299.9).map(Chapter::label).as_deref(), Some("A"));
        assert_eq!(at(&list, 300.0).map(Chapter::label).as_deref(), Some("B"));
        assert_eq!(at(&list, 9_000.0).map(Chapter::label).as_deref(), Some("C"));
        // Un premier chapitre qui ne commence pas à zéro : rien avant lui.
        let late = film(&[(20.0, "A"), (90.0, "B")]);
        assert_eq!(at(&late, 5.0), None);
    }

    #[test]
    fn the_notches_never_touch() {
        let list = film(&[(0.0, "A"), (1.0, "B"), (50.0, "C"), (50.6, "D"), (99.9, "E")]);
        assert_eq!(notches(&list, 100.0, 1000.0), vec![0.01, 0.5]);
        assert_eq!(notches(&list, 0.0, 1000.0), Vec::<f32>::new());
    }
}
