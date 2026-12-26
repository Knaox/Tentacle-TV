//! Les SIDE-CARS de sous-titres d'un fichier gardé, demandés par le CŒUR : la
//! liste de ce qui manque (`plan_fetch_all`), chaque piste demandée par le
//! client Jellyfin de la session — en direct comme par le proxy du serveur
//! Tentacle —, écrite sous `media/<titre>/subs/`, puis le compte posé dans la
//! base (`subtitles_done`). C'est le `fetchAll` de `core/subs.ts`, réseau compris.
//!
//! De son mieux de bout en bout : une piste qui n'arrive pas ne casse rien,
//! elle est dite (`missed`) et se redemandera — ce qui est déjà sur le disque
//! compte sans rien redemander.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::local::{stored, with_base, writer};
use super::step::announce_changed;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::jellyfin::{JellyfinClient, JellyfinRequest};
use crate::offline::engine::queue::get_file;
use crate::offline::engine::store::set_subtitles_done;
use crate::offline::engine::subs::{
    OfflineSubtitleSpec, SubtitleRequest, SubtitleSkip, apply_subtitle_response, parse_specs, plan_fetch_all,
};

/// Ce fichier n'est pas (ou plus) dans la base.
const UNKNOWN_FILE: Refusal = Refusal("offline_unknown_file");

/// Le préfixe du proxy Jellyfin dans les adresses de `plan_fetch_all` (routes
/// du serveur Tentacle) : le client de la session le pose lui-même.
const PROXY_PREFIX: &str = "/api/jellyfin";

/// Une piste qui n'est pas arrivée, et pourquoi : `format` (pas un texte),
/// `path` (nom refusé), `fetch` (réseau, refus, corps vide ou démesuré),
/// `write` (disque plein, droits).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineSubtitleMiss {
    /// Index du flux chez Jellyfin.
    pub index: f64,
    pub lang_tag: String,
    #[ts(type = "\"format\" | \"path\" | \"fetch\" | \"write\"")]
    pub reason: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineSubtitlesReport {
    /// Side-cars sur le disque à la fin, ceux déjà là compris — ce que la
    /// liste dit en `subtitlesDone`.
    pub available: i64,
    /// Pistes prévues à la mise en file (`subtitlesExpected`).
    pub expected: i64,
    pub missed: Vec<OfflineSubtitleMiss>,
}

fn miss(spec: &OfflineSubtitleSpec, reason: SubtitleSkip) -> OfflineSubtitleMiss {
    OfflineSubtitleMiss {
        index: spec.index,
        lang_tag: spec.lang_tag.clone(),
        reason: reason.as_str().to_owned(),
    }
}

/// Le corps d'un side-car, ou `None` pour TOUS les échecs — réseau, refus du
/// serveur, corps démesuré (une erreur de route, pas un gros sous-titre).
async fn body(jellyfin: &JellyfinClient, request: &SubtitleRequest) -> Option<Vec<u8>> {
    let path = request.url.strip_prefix(PROXY_PREFIX).unwrap_or(&request.url);
    // Un 401 ne déconnecte personne : la demande d'avant était un `fetch` nu.
    let response = jellyfin.send(JellyfinRequest::get(path).telemetry()).await.ok()?;
    let fits = i64::try_from(response.body.len()).is_ok_and(|size| size <= request.max_bytes);
    fits.then_some(response.body)
}

/// Le média de ce fichier vient d'être remis au pilote : ses sous-titres viennent en tâche de fond, au
/// mieux. Aucun prévu, ou tous déjà là : rien ne se demande.
pub fn follow(context: &CoreContext, file_id: i64) {
    let wanted = with_base(context, |opened| {
        let file = stored(get_file(opened.engine.db(), file_id))?;
        Ok(file.is_some_and(|file| {
            let expected = file.subtitles_json.as_deref().map_or(0, |json| parse_specs(json).len());
            file.source_path.is_none()
                && expected > 0
                && file.subtitles_done.unwrap_or(0) < i64::try_from(expected).unwrap_or(i64::MAX)
        }))
    });
    if !wanted.unwrap_or(false) {
        return;
    }
    let background = context.clone();
    context.tasks.spawn(async move {
        let _ = fetch(&background, file_id).await;
    });
}

/// Fait venir les sous-titres texte qui manquent à ce fichier, pour le compte
/// de l'appareil (pendant un profil : refusé). L'interface relit ses listes
/// si le compte des side-cars a bougé.
pub async fn fetch(context: &CoreContext, file_id: i64) -> Result<OfflineSubtitlesReport, Refusal> {
    writer(context)?;
    let found = with_base(context, |opened| {
        let file = stored(get_file(opened.engine.db(), file_id))?;
        Ok(file.map(|file| (file, opened.volume.clone())))
    })?;
    let Some((file, volume)) = found else {
        return Err(UNKNOWN_FILE);
    };
    // Un titre de musique n'a pas de sous-titres ; un fichier sans liste non plus.
    let specs = match (&file.source_path, &file.subtitles_json) {
        (None, Some(json)) => parse_specs(json),
        _ => Vec::new(),
    };
    if specs.is_empty() {
        return Ok(OfflineSubtitlesReport::default());
    }
    let plan = plan_fetch_all("", &volume, &file.item_id, &file.media_source_id, &specs);
    let mut report = OfflineSubtitlesReport {
        available: plan.present,
        expected: i64::try_from(specs.len()).unwrap_or(i64::MAX),
        missed: plan
            .skipped
            .iter()
            .map(|skipped| miss(&skipped.spec, skipped.reason))
            .collect(),
    };
    if !plan.requests.is_empty() {
        let jellyfin = context.jellyfin()?;
        // Une à la fois : le serveur extrait chaque piste à coups de ffmpeg.
        for request in &plan.requests {
            let bytes = body(&jellyfin, request).await;
            match apply_subtitle_response(&volume, request, bytes.as_deref()) {
                Ok(()) => report.available += 1,
                Err(reason) => report.missed.push(miss(&request.spec, reason)),
            }
        }
    }
    with_base(context, |opened| {
        stored(set_subtitles_done(
            opened.engine.db(),
            &file.item_id,
            &file.media_source_id,
            report.available,
        ))
    })?;
    if file.subtitles_done != Some(report.available) {
        announce_changed(context);
    }
    Ok(report)
}
