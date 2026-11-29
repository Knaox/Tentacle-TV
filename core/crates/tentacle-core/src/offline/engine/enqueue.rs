//! Mise en file d'un lot : un film seul, ou une saison entière.
//!
//! Portage de `core/enqueue.ts` (offline-core). Le refus est GLOBAL : si
//! l'espace libre — marge de 2 Gio comprise — ne couvre pas le lot plus les
//! transferts déjà promis, rien n'est mis en file. Accepter la moitié d'une
//! saison remplirait le disque au milieu, et l'utilisateur découvrirait le
//! problème six épisodes plus tard.
//!
//! L'espace libre du disque est un PARAMÈTRE (`free_bytes`) : c'est l'hôte
//! qui le mesure.

use rusqlite::Connection;

use super::db::DbResult;
pub use super::enqueue_types::{
    EnqueueError, EnqueueItem, OfflineEnqueueItemInput, OfflineEnqueueOutcome, normalize_enqueue_item,
};
use super::listing::{OfflineKind, set_auto_delete};
use super::meta::{MetaSpec, upsert_item_meta};
use super::paths::has_capacity;
use super::queue::pending_bytes;
use super::rows::{OfflineStatus, OfflineVariant};
use super::store::{ClaimSpec, FileIdentity, claim_or_create_file, find_file, set_light_params};
use super::subs::OfflineSubtitleSpec;
use crate::offline::rules::js_json::{JsObject, JsValue, js_json_stringify};

/// Identifiant Jellyfin, tel qu'il peut entrer dans un chemin de fichier :
/// `^[A-Za-z0-9-]+$`, 64 caractères au plus.
fn valid_id(value: &str) -> bool {
    (1..=64).contains(&value.len()) && value.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
}

/// Extension ou nom de palier : court, minuscule, alphanumérique (`^[a-z0-9]+$`).
fn valid_ext(value: &str) -> bool {
    (1..=5).contains(&value.len())
        && value
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
}

/// Valide le lot. Refuse avec un code STABLE, lu tel quel par l'interface.
///
/// Ces identifiants finissent dans un NOM DE FICHIER : les valider ici est ce
/// qui empêche un serveur — le sien ou un autre — de faire écrire n'importe où.
pub fn validate_batch(items: &[EnqueueItem]) -> Result<(), EnqueueError> {
    if items.is_empty() {
        return Err(EnqueueError::EmptyBatch);
    }
    for item in items {
        let ok = valid_id(&item.item_id)
            && valid_id(&item.media_source_id)
            && valid_ext(&item.container_ext)
            && OfflineVariant::parse(&item.variant).is_some()
            && OfflineKind::parse(&item.kind).is_some()
            && item.preset.as_deref().is_none_or(valid_ext);
        if !ok {
            return Err(EnqueueError::InvalidItem);
        }
    }
    Ok(())
}

/// Chemin relatif du média, figé — le changer rendrait invisible l'existant.
pub fn media_rel_path(item: &EnqueueItem) -> String {
    if item.variant == "original" {
        return format!(
            "media/{}/original-{}.{}",
            item.item_id, item.media_source_id, item.container_ext
        );
    }
    format!(
        "media/{}/light-{}-{}.mp4",
        item.item_id,
        item.media_source_id,
        item.preset.as_deref().unwrap_or("p720")
    )
}

/// L'identité du fichier d'un titre ; rien si sa variante n'en est pas une
/// (aucun fichier ne peut alors lui correspondre).
fn identity_of(item: &EnqueueItem) -> Option<FileIdentity> {
    Some(FileIdentity {
        item_id: item.item_id.clone(),
        media_source_id: item.media_source_id.clone(),
        variant: OfflineVariant::parse(&item.variant)?,
        preset: item.preset.clone(),
    })
}

/// Octets qu'il faudra trouver pour ce lot, transferts déjà promis compris.
///
/// Un fichier existant et non annulé ne compte pas : on va s'y accrocher, pas
/// le reprendre.
pub fn needed_bytes_for(db: &Connection, items: &[EnqueueItem]) -> DbResult<i64> {
    let mut needed = pending_bytes(db)?;
    for item in items {
        let existing = match identity_of(item) {
            Some(identity) => find_file(db, &identity)?,
            None => None,
        };
        let count = existing.is_none_or(|(_, status)| status == OfflineStatus::Canceled);
        if count {
            needed = needed.saturating_add(item.estimated_size.or(item.expected_size).unwrap_or(0));
        }
    }
    Ok(needed)
}

/// `JSON.stringify(item.subtitles)` — ce qui part dans `files.subtitles_json`.
fn subtitles_json(specs: &[OfflineSubtitleSpec]) -> String {
    let entries = specs
        .iter()
        .map(|spec| {
            let mut entry = JsObject::default();
            entry.set("index", JsValue::Number(spec.index));
            entry.set("format", JsValue::String(spec.format.clone()));
            entry.set("langTag", JsValue::String(spec.lang_tag.clone()));
            JsValue::Object(entry)
        })
        .collect();
    js_json_stringify(&JsValue::Array(entries))
}

/// Met le lot en file, ou le refuse en bloc faute de place.
///
/// `margin` : la réserve laissée libre sur le disque — `CAPACITY_MARGIN_BYTES`
/// (2 Gio) par défaut, moins sur un téléphone.
pub fn enqueue_batch(
    db: &Connection,
    user_id: &str,
    items: &[EnqueueItem],
    free_bytes: i64,
    now_ms: i64,
    margin: i64,
) -> Result<OfflineEnqueueOutcome, EnqueueError> {
    validate_batch(items)?;

    let needed = needed_bytes_for(db, items)?;
    // Un besoin si grand que, marge comprise, il ne tient plus dans un entier
    // de la base ne tient sur aucun disque : refusé, sans rien calculer.
    let fits = needed.checked_add(margin).is_some() && has_capacity(needed, free_bytes, margin);
    if needed > 0 && !fits {
        return Ok(OfflineEnqueueOutcome {
            accepted: false,
            needed_bytes: needed,
            free_bytes,
            file_ids: Vec::new(),
        });
    }

    let mut file_ids = Vec::with_capacity(items.len());
    for item in items {
        let meta = MetaSpec {
            item_id: item.item_id.clone(),
            kind: item.kind.clone(),
            series_id: item.series_id.clone(),
            season_id: item.season_id.clone(),
            library_id: item.library_id.clone(),
            runtime_ticks: item.runtime_ticks,
            title: item.title.clone(),
            series_name: item.series_name.clone(),
            index_number: item.index_number,
            parent_index_number: item.parent_index_number,
        };
        upsert_item_meta(db, &meta, now_ms)?;

        let light = item.variant == "light";
        let claim = ClaimSpec {
            // Validé plus haut : la variante est connue.
            identity: identity_of(item).ok_or(EnqueueError::InvalidItem)?,
            user_id: user_id.to_owned(),
            rel_path: media_rel_path(item),
            // L'Allégé n'a pas de taille exacte — le serveur transcode à la
            // volée —, mais son ESTIMATION vaut mieux qu'un vide : sans elle
            // la barre n'a aucun total à montrer, et les octets restants d'un
            // lot comptent zéro. Jamais pour l'Original : c'est sa taille
            // serveur qui sert de contrôle d'intégrité, une estimation y
            // ferait jeter des fichiers sains.
            expected_size: item.expected_size.or(if light { item.estimated_size } else { None }),
            auto_delete_after_watch: item.auto_delete_after_watch,
            now_ms,
        };
        let outcome = claim_or_create_file(db, &claim)?;

        let subtitles = item
            .subtitles
            .as_deref()
            .filter(|specs| !specs.is_empty())
            .map(subtitles_json);
        set_light_params(
            db,
            outcome.file_id,
            item.audio_stream_index,
            item.burn_subtitle_index,
            subtitles.as_deref(),
        )?;

        // Appliqué même sur un claim préexistant : à la nouvelle mise en
        // file, c'est l'intention exprimée dans le dialogue qui gagne.
        if item.auto_delete_after_watch {
            set_auto_delete(
                db,
                user_id,
                outcome.file_id,
                true,
                item.auto_delete_delay_minutes,
                now_ms,
            )?;
        }
        file_ids.push(outcome.file_id);
    }

    Ok(OfflineEnqueueOutcome {
        accepted: true,
        needed_bytes: needed,
        free_bytes,
        file_ids,
    })
}
