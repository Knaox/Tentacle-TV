//! Les droits de lecture du compte face à ce qu'un LECTEUR s'apprête à
//! demander (docs/DROITS-UTILISATEURS.md § 9.2) — la règle partagée, appliquée
//! AVANT de rien demander, par le web, le bureau et les téléviseurs : un mode
//! refusé n'est jamais demandé en douce, et le lecteur dit pourquoi au lieu de
//! recevoir un flux illisible.
//!
//! Portage à l'identique de `rightsVerdict.ts` (shared).

use super::js_math::js_min;
use super::js_url::js_url_search_params;
use super::rights::{PlaybackRefusal, PlaybackRights, RightsSource, playback_refusal};
use super::rights_quality::exceeds_bitrate_cap;
use super::rights_query::RightsQuery;
use super::rights_stream::stream_conversions;

/// Le débit à demander : le palier choisi, borné au plafond de ce client
/// (distant et limité) ; en « Originale », le plafond seul. `None` : aucun.
pub fn rights_bitrate(requested: Option<f64>, rights: Option<&PlaybackRights>) -> Option<f64> {
    let Some(cap) = rights.and_then(|rights| rights.max_bitrate) else {
        return requested;
    };
    Some(requested.map_or(cap, |requested| js_min(requested, cap)))
}

/// `text.split("?")` puis `[first, second = ""]` : ce qui précède le premier
/// `?`, et ce qui le suit jusqu'au `?` suivant (le reste est perdu, comme en
/// JavaScript).
fn split_query(text: &str) -> (&str, &str) {
    let mut parts = text.split('?');
    (parts.next().unwrap_or_default(), parts.next().unwrap_or_default())
}

/// La query d'une URL en paramètres. Une clé répétée garde sa DERNIÈRE valeur
/// (et sa première place), comme `Object.fromEntries`. Le TypeScript écrit
/// dans un objet : un paramètre nommé `__proto__` n'y laisse aucune trace.
fn query_params(query: &str) -> RightsQuery {
    RightsQuery::from_pairs(
        js_url_search_params(query)
            .into_iter()
            .filter(|(name, _)| name != "__proto__"),
    )
}

/// Le refus que mérite la lecture négociée : le fichier tel quel
/// (`direct_play`), ou l'URL de conversion que Jellyfin rend
/// (`transcoding_path`, telle qu'elle partira) ; rien de jouable du tout,
/// alors qu'une conversion est refusée au compte : c'est elle qui manque.
/// Sans droits connus : rien à juger.
pub fn negotiated_refusal(
    rights: Option<&PlaybackRights>,
    source: &RightsSource,
    direct_play: bool,
    transcoding_path: Option<&str>,
) -> Option<PlaybackRefusal> {
    let rights = rights?;
    if !rights.media_playback {
        return Some(PlaybackRefusal::PlaybackNotAllowed);
    }
    if direct_play {
        return None;
    }
    let Some(transcoding_path) = transcoding_path.filter(|path| !path.is_empty()) else {
        let all_conversions = rights.video_transcoding && rights.audio_transcoding && rights.remuxing;
        return (!all_conversions).then_some(PlaybackRefusal::ConversionNotAllowed);
    };
    let (path, query) = split_query(transcoding_path.trim_start_matches('/'));
    let conversions = stream_conversions(path, &query_params(query), Some(source));
    playback_refusal(rights, conversions.as_ref())
}

/// `base.search(/\/(videos|audio)\//i)` : où commence `/videos/` ou `/audio/`,
/// le plus à gauche des deux.
fn stream_path_start(base: &str) -> Option<usize> {
    let lowered = base.to_ascii_lowercase();
    match (lowered.find("/videos/"), lowered.find("/audio/")) {
        (Some(videos), Some(audio)) => Some(videos.min(audio)),
        (videos, audio) => videos.or(audio),
    }
}

/// Le refus que mérite une URL de flux FABRIQUÉE par le lecteur (mpv : fichier
/// tel quel, ou palier par `plan_stream`) : la même règle que le proxy, jugée
/// sur le chemin `…/Videos/{id}/…` et sa query. Le fichier tel quel au-dessus
/// du plafond d'un client distant exigerait de réencoder l'image.
pub fn built_url_refusal(rights: &PlaybackRights, url: &str, source: Option<&RightsSource>) -> Option<PlaybackRefusal> {
    if !rights.media_playback {
        return Some(PlaybackRefusal::PlaybackNotAllowed);
    }
    let (base, query) = split_query(url);
    let at = stream_path_start(base)?;
    let conversions = stream_conversions(&base[at + 1..], &query_params(query), source);
    if let Some(refusal) = playback_refusal(rights, conversions.as_ref()) {
        return Some(refusal);
    }
    let as_is = !conversions.is_some_and(|conversions| conversions.container);
    (as_is && !rights.video_transcoding && exceeds_bitrate_cap(source, rights))
        .then_some(PlaybackRefusal::ConversionNotAllowed)
}

/// Le refus connu AVANT toute requête, d'après la fiche seule : la lecture
/// interdite, ou un fichier au-dessus du plafond de ce client sans le droit de
/// le réencoder (aucun palier possible, cf. `rights_cap_tier`). Le reste se
/// juge sur l'URL (`built_url_refusal`) ou la proposition de Jellyfin
/// (`negotiated_refusal`).
pub fn upfront_refusal(rights: &PlaybackRights, source: Option<&RightsSource>) -> Option<PlaybackRefusal> {
    if !rights.media_playback {
        return Some(PlaybackRefusal::PlaybackNotAllowed);
    }
    (!rights.video_transcoding && exceeds_bitrate_cap(source, rights)).then_some(PlaybackRefusal::ConversionNotAllowed)
}
