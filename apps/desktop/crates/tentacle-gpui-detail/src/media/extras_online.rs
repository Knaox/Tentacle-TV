//! LES VIDÉOS EN LIGNE de la rangée « Extras » — `catalogTiles` (`shared/extras/catalogExtras.ts`) : avec
//! le catalogue du serveur, ses vidéos YouTube et Dailymotion de la portée de la fiche, dans l'ordre du
//! serveur (la langue du serveur d'abord), APRÈS les extras locaux ; chaque tuile dit sa version, « Teaser »
//! et son origine (« VF · YouTube », « VOSTFR · AlloCiné »). Le plan des portées suit `ficheExtrasPlan`
//! (moteur `library/detail/extras.rs`) : film, tout ; série, tout, chaque tuile disant sa saison ; épisode,
//! SA saison si le catalogue la met en tête, sinon tout.
//!
//! Le clic ouvre la visionneuse du lecteur (`player::OpenTrailer`) dès qu'elle est enregistrée ; sans elle,
//! la vidéo s'ouvre dans le navigateur (`shouldOpenYouTubeExternally` de CEF, le paquet DMG).
use gpui::App;
use serde_json::{Value, json};
use tentacle_client::{FicheTrailers, FicheView, TrailerEntry, TrailerPlayback, TrailerTarget};
use tentacle_gpui_kit::{i18n, route, t};

/// Une tuile du catalogue.
#[derive(Clone)]
pub struct OnlineTile {
    /// `trailerPlaybackKey` : `yt:<id>`, `dm:<id>`.
    pub key: String,
    pub title: String,
    pub subtitle: String,
    pub thumb_url: String,
    /// L'adresse publique (`trailerPublicUrl`).
    pub public_url: String,
}

fn relayed(entry: &TrailerEntry) -> bool {
    matches!(
        entry.playback,
        TrailerPlayback::Youtube { .. } | TrailerPlayback::Dailymotion { .. }
    )
}

/// La saison de la portée d'une entrée (`{"kind":"season","season":3}`).
fn season_of(entry: &TrailerEntry) -> Option<f64> {
    let scope = serde_json::to_value(&entry.scope).ok()?;
    (scope.get("kind").and_then(Value::as_str) == Some("season"))
        .then(|| scope.get("season").and_then(Value::as_f64))
        .flatten()
}

/// `trailerVersionLabelKey` : en français VF / VOSTFR / VO, sinon la version telle quelle.
fn version_key(version: &str, language: Option<&str>) -> Option<&'static str> {
    let french = language.is_some_and(|language| {
        language
            .split(['-', '_'])
            .next()
            .is_some_and(|code| code.eq_ignore_ascii_case("fr"))
    });
    match (version, french) {
        ("localized", true) => Some("vf"),
        ("subtitled", true) => Some("vostfr"),
        ("original", true) => Some("vo"),
        ("localized", false) => Some("localized"),
        ("subtitled", false) => Some("subtitled"),
        ("original", false) => Some("original"),
        _ => None,
    }
}

/// Les entrées que la rangée montre (`ficheExtrasPlan` : `catalog`).
fn scoped<'a>(view: &FicheView, trailers: &'a FicheTrailers) -> Vec<&'a TrailerEntry> {
    let all: Vec<&TrailerEntry> = trailers.entries.iter().filter(|entry| relayed(entry)).collect();
    if view.kind != "Episode" {
        return all;
    }
    let mine = view.season_number;
    let season_first = all
        .first()
        .is_some_and(|first| mine.is_some() && season_of(first) == mine);
    if season_first {
        all.into_iter().filter(|entry| season_of(entry) == mine).collect()
    } else {
        all
    }
}

/// Les tuiles en ligne ; vide sans catalogue.
pub fn tiles(view: &FicheView, trailers: &FicheTrailers) -> Vec<OnlineTile> {
    if !trailers.catalog {
        return Vec::new();
    }
    let language = trailers.language.as_deref();
    // Une série réunit ses saisons : chaque tuile dit la sienne.
    let mixed = view.kind == "Series";
    scoped(view, trailers)
        .into_iter()
        .filter_map(|entry| {
            let (key, thumb_url, public_url, origin) = match &entry.playback {
                TrailerPlayback::Youtube { yt_id } => (
                    format!("yt:{yt_id}"),
                    format!("https://i.ytimg.com/vi/{yt_id}/hqdefault.jpg"),
                    format!("https://www.youtube.com/watch?v={yt_id}"),
                    "youtube",
                ),
                TrailerPlayback::Dailymotion { video_id } => (
                    format!("dm:{video_id}"),
                    format!("https://www.dailymotion.com/thumbnail/video/{video_id}"),
                    format!("https://www.dailymotion.com/video/{video_id}"),
                    "dailymotion",
                ),
                TrailerPlayback::Jellyfin { .. } => return None,
            };
            let origin = if entry.source == "allocine" { "allocine" } else { origin };
            let parts: Vec<String> = [
                mixed
                    .then(|| season_of(entry))
                    .flatten()
                    .map(|season| t!("downloads:seasonLabel", num = season)),
                version_key(&entry.version, language).map(|key| i18n::tr(&format!("common:trailerVersion_{key}"))),
                (entry.r#type == "teaser").then(|| i18n::tr("common:extraKindTeaser")),
                Some(i18n::tr(&format!("common:trailerOrigin_{origin}"))),
            ]
            .into_iter()
            .flatten()
            .collect();
            Some(OnlineTile {
                key,
                title: entry.name.clone(),
                subtitle: parts.join(" · "),
                thumb_url,
                public_url,
            })
        })
        .collect()
}

/// Ouvre une vidéo en ligne : la visionneuse du lecteur si elle est enregistrée, sinon le navigateur.
pub fn open(item_id: &str, tile: &OnlineTile, cx: &mut App) {
    // La clé du lecteur est l'identifiant BRUT de la vidéo (`ytId`, `videoId`), sans le préfixe de la tuile.
    let video = tile.key.split_once(':').map_or(tile.key.as_str(), |(_, id)| id);
    open_key(item_id, Some(video), &tile.public_url, cx);
}

/// `trailer_key` : une entrée du catalogue ; `None` : la cible du bouton de la fiche (`FicheTrailers.target`).
fn open_key(item_id: &str, trailer_key: Option<&str>, public_url: &str, cx: &mut App) {
    let data = json!({
        "item_id": item_id,
        "trailer_key": trailer_key,
        "lang": i18n::current_lang().code(),
    });
    match cx.build_action("player::OpenTrailer", Some(data)) {
        // Envoyée APRÈS le clic : dans un `on_click`, la propagation repartirait (piège relevé par `accueil`).
        Ok(action) => cx.defer(move |cx| cx.dispatch_action(action.as_ref())),
        Err(_) => cx.open_url(public_url),
    }
}

/// Le bouton « Bande-annonce » de la scène (`TrailerButton`) : toute bande-annonce, locale comme en ligne,
/// au lecteur de bandes-annonces (M-11 : la locale aussi — jamais un rapport de lecture pour elle).
pub fn open_target(item_id: &str, target: &TrailerTarget, cx: &mut App) {
    match target {
        TrailerTarget::Local { item_id: local } => open_local(item_id, local, cx),
        TrailerTarget::Remote { trailer } => open_key(item_id, None, &trailer.url, cx),
        TrailerTarget::Relay { entry } => {
            let url = match &entry.playback {
                TrailerPlayback::Youtube { yt_id } => format!("https://www.youtube.com/watch?v={yt_id}"),
                TrailerPlayback::Dailymotion { video_id } => format!("https://www.dailymotion.com/video/{video_id}"),
                TrailerPlayback::Jellyfin { item_id: local } => return open_local(item_id, local, cx),
            };
            open_key(item_id, None, &url, cx);
        }
    }
}

/// Une bande-annonce de la bibliothèque : au lecteur de bandes-annonces (sa clé est l'élément
/// Jellyfin) ; sans lui, au lecteur.
fn open_local(item_id: &str, local: &str, cx: &mut App) {
    let data = json!({
        "item_id": item_id,
        "trailer_key": local,
        "lang": i18n::current_lang().code(),
    });
    match cx.build_action("player::OpenTrailer", Some(data)) {
        Ok(action) => cx.defer(move |cx| cx.dispatch_action(action.as_ref())),
        Err(_) => route::navigate(format!("/watch/{local}"), cx),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_version_se_dit_en_francais_selon_la_langue_du_catalogue() {
        assert_eq!(version_key("localized", Some("fr-FR")), Some("vf"));
        assert_eq!(version_key("subtitled", Some("fr")), Some("vostfr"));
        assert_eq!(version_key("original", Some("FR")), Some("vo"));
        assert_eq!(version_key("localized", Some("en")), Some("localized"));
        assert_eq!(version_key("unknown", Some("fr")), None);
        assert_eq!(version_key("original", None), Some("original"));
    }
}
