//! Les sous-titres texte, en side-cars.
//!
//! Portage de `core/subs.ts` (offline-core). Pris par le proxy — c'est
//! Jellyfin qui convertit le format — et rangés sous `media/<itemId>/subs/`.
//! Les sous-titres IMAGE (PGS, VobSub) ne se convertissent pas en texte :
//! hors ligne, ils n'existent qu'incrustés dans une variante allégée.
//!
//! De son mieux de bout en bout : un sous-titre manquant ne bloque jamais le
//! média.
//!
//! Le réseau reste à l'appelant. `fetchAll` devient donc deux temps :
//! `plan_fetch_all` rend la LISTE de ce qu'il faut demander (adresse, chemin
//! où l'écrire), `apply_subtitle_response` applique UNE réponse. Le nombre de
//! side-cars disponibles — ce que rendait `fetchAll` — vaut `plan.present`
//! plus les réponses appliquées avec succès.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::files::Volume;
use super::json::{as_array, as_integer, as_string, field, parse_json_text};
use super::paths::safe_join;
use crate::playback::js_number::js_number_string;

/// Plafond d'un side-car (`MAX_SUBTITLE_BYTES` de `fetcher.ts`).
pub const MAX_SUBTITLE_BYTES: i64 = 15 * 1024 * 1024;

/// Un side-car prévu. ⚠️ Ces noms sont ceux du JSON rangé en base
/// (`files.subtitles_json`) : ils ne se renomment pas.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct OfflineSubtitleSpec {
    /// Index du `MediaStream` côté Jellyfin (un nombre de JavaScript).
    pub index: f64,
    /// Format cible : `srt`, `ass` ou `vtt` — tout autre est sauté à la récupération.
    #[ts(type = "\"srt\" | \"ass\" | \"vtt\"")]
    pub format: String,
    /// Étiquette de fichier construite côté client (« fre-forced »).
    pub lang_tag: String,
}

const FORMATS: [&str; 3] = ["srt", "ass", "vtt"];

/// L'étiquette entre dans un NOM DE FICHIER : elle est re-nettoyée ici même
/// si le client l'a déjà fait. Un identifiant qui ne laisse rien devient
/// `und` plutôt qu'une chaîne vide, qui se confondrait entre pistes.
pub fn sanitize_tag(tag: &str) -> String {
    let clean: String = tag
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
        .take(40)
        .collect();
    if clean.is_empty() {
        "und".to_owned()
    } else {
        clean.to_ascii_lowercase()
    }
}

/// Analyse la liste rangée en base. Tolère un JSON abîmé : une entrée
/// incomplète est sautée, pas fatale.
pub fn parse_specs(json: &str) -> Vec<OfflineSubtitleSpec> {
    let raw = parse_json_text(json);
    let Some(entries) = as_array(&raw) else {
        return Vec::new();
    };
    entries
        .iter()
        .filter_map(|entry| {
            let index = field(entry, "index").and_then(as_integer)?;
            let format = field(entry, "format").and_then(as_string)?;
            let lang_tag = field(entry, "langTag").and_then(as_string);
            Some(OfflineSubtitleSpec {
                index,
                format: format.to_owned(),
                lang_tag: lang_tag.unwrap_or("und").to_owned(),
            })
        })
        .collect()
}

/// Chemin relatif d'un side-car.
pub fn subtitle_rel_path(item_id: &str, spec: &OfflineSubtitleSpec) -> String {
    format!(
        "media/{item_id}/subs/{}-{}.{}",
        js_number_string(spec.index),
        sanitize_tag(&spec.lang_tag),
        spec.format
    )
}

/// Pourquoi une piste n'est pas arrivée — assez pour distinguer le serveur du disque.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubtitleSkip {
    Format,
    Path,
    Fetch,
    Write,
}

impl SubtitleSkip {
    /// Le mot du TypeScript, tel qu'il part dans le journal.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Format => "format",
            Self::Path => "path",
            Self::Fetch => "fetch",
            Self::Write => "write",
        }
    }
}

/// Un side-car à demander au serveur.
#[derive(Clone, Debug, PartialEq)]
pub struct SubtitleRequest {
    pub spec: OfflineSubtitleSpec,
    /// Route du proxy Jellyfin du serveur Tentacle (contrat gelé).
    pub url: String,
    /// Où l'écrire : le chemin complet, déjà confiné sous la racine.
    pub target: String,
    /// Borne de lecture de la réponse.
    pub max_bytes: i64,
}

/// Une piste sautée avant toute demande, et pourquoi.
#[derive(Clone, Debug, PartialEq)]
pub struct SubtitleSkipped {
    pub spec: OfflineSubtitleSpec,
    pub reason: SubtitleSkip,
}

/// Ce qu'il y a à faire pour les side-cars d'un fichier.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SubtitlePlan {
    /// Side-cars déjà sur le disque : ils comptent, sans rien demander —
    /// c'est ce qui permet à la réparation de repasser sans coût.
    pub present: i64,
    /// La seule trace d'une piste perdue (le `onSkipped` du TypeScript).
    pub skipped: Vec<SubtitleSkipped>,
    /// Les side-cars manquants, dans l'ordre de la liste.
    pub requests: Vec<SubtitleRequest>,
}

/// La liste de ce qu'il faut demander pour que chaque sous-titre texte soit
/// sur le disque.
pub fn plan_fetch_all(
    server_url: &str,
    volume: &Volume,
    item_id: &str,
    media_source_id: &str,
    specs: &[OfflineSubtitleSpec],
) -> SubtitlePlan {
    let mut plan = SubtitlePlan::default();
    let skip = |plan: &mut SubtitlePlan, spec: &OfflineSubtitleSpec, reason| {
        plan.skipped.push(SubtitleSkipped {
            spec: spec.clone(),
            reason,
        });
    };
    for spec in specs {
        if !FORMATS.contains(&spec.format.as_str()) || spec.index < 0.0 {
            skip(&mut plan, spec, SubtitleSkip::Format);
            continue;
        }
        let Ok(target) = safe_join(volume, &subtitle_rel_path(item_id, spec)) else {
            skip(&mut plan, spec, SubtitleSkip::Path);
            continue;
        };
        if volume.files.exists(&target) {
            plan.present += 1;
            continue;
        }
        let url = format!(
            "{server_url}/api/jellyfin/Videos/{item_id}/{media_source_id}/Subtitles/{}/Stream.{}",
            js_number_string(spec.index),
            spec.format
        );
        plan.requests.push(SubtitleRequest {
            spec: spec.clone(),
            url,
            target,
            max_bytes: MAX_SUBTITLE_BYTES,
        });
    }
    plan
}

/// Applique la réponse à UNE demande. `Ok` : le side-car est sur le disque.
///
/// `bytes` : le corps reçu ; `None` couvre TOUS les échecs du réseau (délai
/// dépassé, refus du serveur) — avec le corps vide, ils valent `Fetch`, et la
/// réparation repassera au retour du réseau. `Write` : disque plein ou
/// droits — le média reste lisible sans ses sous-titres.
///
/// Un side-car arrivé entre-temps (deux pistes au même nom de fichier) compte
/// sans rien réécrire : le TypeScript, qui les prenait une à une, ne
/// redemandait pas la seconde.
pub fn apply_subtitle_response(
    volume: &Volume,
    request: &SubtitleRequest,
    bytes: Option<&[u8]>,
) -> Result<(), SubtitleSkip> {
    let files = &volume.files;
    if files.exists(&request.target) {
        return Ok(());
    }
    let Some(bytes) = bytes.filter(|bytes| !bytes.is_empty()) else {
        return Err(SubtitleSkip::Fetch);
    };
    files
        .mkdirp(&files.dirname(&request.target))
        .and_then(|()| files.write_bytes(&request.target, bytes))
        .map_err(|_| SubtitleSkip::Write)
}
