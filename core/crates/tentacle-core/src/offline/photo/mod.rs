//! LA PHOTO d'un titre gardé, prise PAR LE MOTEUR (vague 4I, contrat du hors ligne § 6) : tout ce
//! qu'il faut pour le vivre hors ligne comme en ligne, rangé sous `meta/` du volume — la fiche avec
//! ses personnes, chapitres, flux et manifeste trickplay (`item.json`, lue AVEC le compte : sans lui,
//! Jellyfin 10.11 refuse), sa série et sa saison, les images (disposition d'aujourd'hui), la photo de
//! chaque personne (`meta/people/<id>.jpg`), les planches trickplay et les passages résolus.
//!
//! Au mieux : rien ne bloque le média ; `images_state` dit ce qui a réussi, `meta_version` (7) dit à
//! la REPRISE qu'un titre gardé avant ce correctif est à compléter (`complete_pending` : une fois,
//! en ligne, un titre à la fois). Jamais hors ligne, jamais pendant un profil.

pub(super) mod fetch;
mod library;
mod parts;
#[cfg(test)]
mod tests;

use serde_json::Value;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::jellyfin::JellyfinRequest;
use crate::library::remote::detail::MEDIA_ITEM_FIELDS;
use crate::offline::engine::meta::{CURRENT_META_VERSION, mark_snapshot_done};
use crate::offline::runtime::announce_changed;
use crate::offline::runtime::local::{viewer, with_base};
use crate::offline::state::OfflineState;

/// Les champs de la série et de la saison (`kParentFields`, plus les images et le compte des enfants).
const PARENT_FIELDS: &str = "Overview,Genres,People,Studios,Taglines,ProviderIds,ChildCount";

/// La photo est-elle possible ? En ligne, et pour le compte qui voit le hors ligne.
fn able(context: &CoreContext) -> Option<String> {
    if crate::connectivity::offline_now(context) {
        return None;
    }
    viewer(context).ok().flatten()
}

/// Prend la photo d'un titre ; rend ce qui a réussi (`item`, `series`, `primary`…).
pub async fn take(context: &CoreContext, item_id: &str) -> Result<Vec<&'static str>, Refusal> {
    let user_id = able(context).ok_or(Refusal("offline"))?;
    let jellyfin = context.jellyfin()?;
    let volume = with_base(context, |opened| Ok(opened.volume.clone()))?;
    let spec = with_base(context, |opened| {
        Ok(crate::offline::engine::meta::get_spec(opened.engine.db(), item_id)
            .ok()
            .flatten())
    })?;
    let dir = format!("meta/{item_id}");
    let mut done: Vec<&'static str> = Vec::new();

    let request = JellyfinRequest::get(format!("/Users/{user_id}/Items/{item_id}"))
        .query("Fields", MEDIA_ITEM_FIELDS)
        .query("EnableUserData", "true");
    let item = fetch::json_to(&jellyfin, request, &volume, &format!("{dir}/item.json")).await;
    if item.is_some() {
        done.push("item");
    }
    let text = |value: &Option<Value>, key: &str| {
        value
            .as_ref()
            .and_then(|value| value.get(key))
            .and_then(Value::as_str)
            .filter(|text| !text.is_empty())
            .map(str::to_owned)
    };
    let series_id = text(&item, "SeriesId").or_else(|| spec.as_ref().and_then(|spec| spec.series_id.clone()));
    let season_id = text(&item, "SeasonId").or_else(|| spec.as_ref().and_then(|spec| spec.season_id.clone()));
    let mut parents: Vec<Value> = Vec::new();
    for (parent, name, label) in [
        (&series_id, "series.json", "series"),
        (&season_id, "season.json", "season"),
    ] {
        let Some(parent) = parent else { continue };
        let request = JellyfinRequest::get(format!("/Users/{user_id}/Items/{parent}")).query("Fields", PARENT_FIELDS);
        if let Some(value) = fetch::json_to(&jellyfin, request, &volume, &format!("{dir}/{name}")).await {
            parents.push(value);
            done.push(label);
        }
    }

    done.extend(parts::images(&jellyfin, &volume, item_id, series_id.as_deref()).await);
    if library::keep_library(context, &jellyfin, &user_id, item_id).await {
        done.push("library");
    }
    let mut people: Vec<&Value> = Vec::new();
    for source in item.iter().chain(parents.iter()) {
        people.extend(source.get("People").and_then(Value::as_array).into_iter().flatten());
    }
    if parts::people(&jellyfin, &volume, &people).await > 0 {
        done.push("people");
    }
    if let Some(item) = &item
        && parts::trickplay(&jellyfin, &volume, item_id, item).await > 0
    {
        done.push("trickplay");
    }
    if parts::segments(context, &volume, item_id).await {
        done.push("segments");
    }

    // Sans sa fiche, la photo n'est pas faite : elle se retentera à la prochaine reprise.
    if item.is_some() {
        let state = serde_json::json!({ "ok": done }).to_string();
        let now_ms = context.now_ms();
        with_base(context, |opened| {
            let _ = mark_snapshot_done(opened.engine.db(), item_id, &state, now_ms);
            Ok(())
        })?;
    }
    announce_changed(context);
    Ok(done)
}

/// Les titres à (re)photographier : gardés (complets ou en cours) par ce compte, photo d'avant v7.
fn pending(context: &CoreContext, user_id: &str) -> Vec<String> {
    with_base(context, |opened| {
        let mut statement = opened
            .engine
            .db()
            .prepare(
                "SELECT DISTINCT m.item_id FROM item_meta m
                 JOIN files f ON f.item_id = m.item_id AND f.status IN ('complete','downloading','queued','paused')
                 JOIN claims c ON c.file_id = f.id AND c.jellyfin_user_id = ?1
                 WHERE COALESCE(m.meta_version, 0) < ?2 ORDER BY m.updated_at DESC",
            )
            .map_err(|_| Refusal("offline_store"))?;
        let rows = statement
            .query_map(rusqlite::params![user_id, CURRENT_META_VERSION], |row| row.get(0))
            .map_err(|_| Refusal("offline_store"))?;
        Ok(rows.filter_map(Result::ok).collect())
    })
    .unwrap_or_default()
}

/// Complète, UNE fois et en ligne, la photo des titres gardés avant ce correctif (et de ceux dont la
/// photo n'a pas pu se prendre) — un titre à la fois, en tâche de fond ; s'arrête au hors ligne.
pub async fn complete_pending(context: &CoreContext) {
    if context.with_state(|state: &mut OfflineState| std::mem::replace(&mut state.local.photographing, true)) {
        return;
    }
    if let Some(user_id) = able(context) {
        // La bibliothèque des titres gardés avant qu'elle fasse partie de la photo : une requête chacun.
        if let Ok(jellyfin) = context.jellyfin() {
            for item_id in library::without_library(context, &user_id) {
                if able(context).is_none() {
                    break;
                }
                library::keep_library(context, &jellyfin, &user_id, &item_id).await;
            }
        }
        for item_id in pending(context, &user_id) {
            // Hors ligne, ou un profil ouvert : la reprise s'arrête (elle repartira) ; un titre qui
            // échoue n'arrête pas les suivants.
            if able(context).is_none() {
                break;
            }
            let _ = take(context, &item_id).await;
        }
    }
    context.with_state(|state: &mut OfflineState| state.local.photographing = false);
}

/// Lance la photo de titres qu'on vient de garder (en tâche de fond), puis la reprise des autres.
pub fn after_keep(context: &CoreContext, item_ids: Vec<String>) {
    let task = context.clone();
    context.tasks.spawn(async move {
        for item_id in item_ids {
            if take(&task, &item_id).await.is_err() {
                break;
            }
        }
    });
}

/// Lance la reprise des photos d'avant (au démarrage en ligne, au retour du réseau).
pub fn resume_pending(context: &CoreContext) {
    let task = context.clone();
    context.tasks.spawn(async move { complete_pending(&task).await });
}
