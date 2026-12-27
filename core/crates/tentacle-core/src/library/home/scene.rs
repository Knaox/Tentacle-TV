//! LA SCÈNE de l'accueil : la bannière et « Là où vous en étiez » n'en font qu'une. Ce module dit quels titres
//! y passent, et ce qu'elle écrit d'un titre commencé (le temps qui reste, où l'on en est d'une série). Les
//! mots sont au client ; tout est PUR.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::jellyfin::models::MediaItem;
use crate::playback::tracking::minutes_to_go;

/// Le bandeau passe par tant de titres au plus (`HERO_MEDIA_MAX`).
const TURNING_MAX: usize = super::hero::HERO_MEDIA_MAX;

/// Le temps qu'il reste à voir, jamais sous une minute.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, rename = "SceneTimeLeft")]
pub struct TimeLeft {
    #[ts(type = "number")]
    pub hours: i64,
    #[ts(type = "number")]
    pub minutes: i64,
}

/// `None` : fini. PUR.
pub fn minutes_left(total: i64, at: i64) -> Option<TimeLeft> {
    #[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
    let minutes = minutes_to_go(total as f64, at as f64)? as i64;
    Some(TimeLeft {
        hours: minutes / 60,
        minutes: minutes % 60,
    })
}

/// Ce qui reste d'un titre ; `None` : pas entamé, ou une durée inconnue.
pub fn time_left(item: &MediaItem) -> Option<TimeLeft> {
    let total = item.run_time_ticks.filter(|ticks| *ticks > 0)?;
    let at = item.user_data.as_ref()?.playback_position_ticks.filter(|at| *at > 0)?;
    minutes_left(total, at)
}

/// Où l'on en est d'une série.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SceneEpisode {
    /// `null` : un hors-série (`episode` porte son numéro), ou un épisode sans numéro.
    pub season: Option<i32>,
    pub episode: Option<i32>,
    pub name: Option<String>,
}

/// L'épisode que montre ce titre ; `None` : ce n'en est pas un, ou Jellyfin ne sait ni son numéro ni son nom.
pub fn scene_episode(item: &MediaItem) -> Option<SceneEpisode> {
    if item.r#type != "Episode" {
        return None;
    }
    let (season, episode) = match (item.parent_index_number, item.index_number) {
        (Some(0), Some(episode)) => (None, Some(episode)),
        (Some(season), Some(episode)) => (Some(season), Some(episode)),
        _ => (None, None),
    };
    let name = Some(item.name.clone()).filter(|name| !name.is_empty());
    (episode.is_some() || name.is_some()).then_some(SceneEpisode { season, episode, name })
}

/// Les titres de la scène : ceux de la bande (les reprises), et ceux que montre le bandeau.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SceneOrder<T> {
    pub strip: Vec<T>,
    pub turning: Vec<T>,
}

/// `resume` : les reprises (vide si la rangée est masquée ou sans rien) ; `slides` : les titres du bandeau ;
/// `follows` : il est réglé sur « Reprendre » (ou n'a pas de recommandation) et passe par les premières.
pub fn scene_order<T: Clone>(resume: Vec<T>, slides: Vec<T>, follows: bool) -> SceneOrder<T> {
    if follows && !resume.is_empty() {
        let turning = resume.iter().take(TURNING_MAX).cloned().collect();
        return SceneOrder { strip: resume, turning };
    }
    let strip = match (resume.is_empty(), slides.len()) {
        (true, 2..) => slides.clone(),
        _ => resume,
    };
    SceneOrder { strip, turning: slides }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn item(value: serde_json::Value) -> MediaItem {
        serde_json::from_value(value).expect("titre")
    }

    #[test]
    fn the_time_left_is_never_nothing_and_a_new_title_has_none() {
        let hour = 36_000_000_000_i64;
        let film = |at: i64| {
            item(
                json!({ "Id": "f", "Name": "F", "Type": "Movie", "RunTimeTicks": 2 * hour,
                "UserData": { "PlaybackPositionTicks": at } }),
            )
        };
        let left = |at| time_left(&film(at)).map(|left| (left.hours, left.minutes));
        assert_eq!(left(hour / 2), Some((1, 30)));
        assert_eq!(left(2 * hour - 1), Some((0, 1)));
        assert_eq!((left(0), left(2 * hour)), (None, None));
    }

    #[test]
    fn what_is_left_stops_at_the_end() {
        const MINUTE: i64 = 600_000_000;
        let left = |total, at| minutes_left(total, at).map(|left| (left.hours, left.minutes));
        assert_eq!(left(100 * MINUTE, 40 * MINUTE), Some((1, 0)));
        assert_eq!(left(100 * MINUTE, 100 * MINUTE - 1), Some((0, 1)));
        assert_eq!(left(100 * MINUTE, 100 * MINUTE), None);
        assert_eq!(left(10 * MINUTE, 12 * MINUTE), None);
    }

    #[test]
    fn an_episode_says_its_season_a_special_only_its_number() {
        let episode = |season: Option<i32>, number: Option<i32>, name: &str| {
            scene_episode(&item(json!({ "Id": "e", "Name": name, "Type": "Episode",
                "ParentIndexNumber": season, "IndexNumber": number })))
            .map(|one| (one.season, one.episode, one.name))
        };
        assert_eq!(
            episode(Some(1), Some(3), "Llamigos"),
            Some((Some(1), Some(3), Some("Llamigos".into())))
        );
        assert_eq!(
            episode(Some(0), Some(2), "Noël"),
            Some((None, Some(2), Some("Noël".into())))
        );
        assert_eq!(episode(None, Some(2), ""), None);
        assert_eq!(
            scene_episode(&item(json!({ "Id": "m", "Name": "M", "Type": "Movie" }))),
            None
        );
    }

    #[test]
    fn the_scene_follows_the_strip_or_keeps_its_own_titles() {
        let list = |ids: &[&'static str]| ids.to_vec();
        let long: Vec<&str> = vec!["a", "b", "c", "d", "e", "f"];
        let followed = scene_order(long.clone(), list(&["z"]), true);
        assert_eq!(
            (followed.strip.len(), followed.turning),
            (6, list(&["a", "b", "c", "d", "e"]))
        );
        let apart = scene_order(list(&["a"]), list(&["x", "y"]), false);
        assert_eq!((apart.strip, apart.turning), (list(&["a"]), list(&["x", "y"])));
        // Rien à reprendre : le bandeau fait la bande, dès deux titres.
        assert_eq!(scene_order(vec![], list(&["x", "y"]), true).strip, list(&["x", "y"]));
        assert!(scene_order(vec![], list(&["x"]), false).strip.is_empty());
    }
}
