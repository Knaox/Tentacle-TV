//! Ce que l'analyse de FIN DE MÉDIA a lu — et comment ça se verse dans les bornes.
//!
//! Portage à l'identique de `tailVerdict.ts` (shared). Le serveur lit la fin
//! de chaque film et de chaque épisode (les vignettes trickplay disent où
//! défile le texte) : il en tire le DÉBUT du générique et les SCÈNES qui le
//! suivent. Le verdict arrive ici déjà jugé.
//!
//! Les génériques se dessinent AUTOUR des scènes : du début du générique à la
//! première scène, d'une scène à la suivante, puis de la dernière jusqu'au
//! bout. Le verdict REMPLACE les génériques des fournisseurs dès qu'il a
//! trouvé une scène, quand aucun fournisseur n'en signalait, et quand leur
//! marqueur tombait en plein film (`overrides`). Sans scène trouvée, il ne
//! les touche que pour retirer une scène qui n'existe pas : un générique qui
//! s'arrête EN PLEIN défilement, ou juste avant l'APERÇU du prochain épisode.
//! Sinon il se tait — un fournisseur qui a vu une scène que l'analyse a
//! manquée garde raison.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::bounds::{RawSegmentBounds, SegmentBoundsByType};
use super::js_math::js_max;
use super::types::{POST_CREDITS_MIN_MS, SegmentSource, SegmentType};

/// Une scène après le début du générique, en ms de média.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TailScene {
    pub start_ms: f64,
    pub end_ms: f64,
}

/// Le verdict de l'analyse de fin de média, tel qu'il est rangé en base.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TailVerdict {
    /// Le début du générique : le film s'arrête là.
    pub credits_start_ms: f64,
    /// Les scènes qui suivent ce début, triées.
    pub scenes: Vec<TailScene>,
    /// Le défilement vu à l'image, [début, fin) ; `null` sans texte qui défile.
    pub crawl: Option<[f64; 2]>,
    /// L'audio a été écouté. Plus jamais depuis le retrait de l'analyse audio :
    /// seuls des verdicts rangés avant le disent encore, et ils restent valables.
    pub audio: bool,
    /// L'aperçu du prochain épisode qui clôt le fichier, [début, fin) — jamais
    /// une scène. Absent des verdicts rangés avant lui.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub preview: Option<[f64; 2]>,
    /// Le marqueur du fournisseur tombait en plein film : le verdict remplace
    /// ses génériques même sans scène trouvée.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub overrides: Option<bool>,
}

/// Un générique plus court ne mérite pas de bouton.
const TAIL_OUTRO_MIN_MS: f64 = 20_000.0;
/// Le générique final, après la dernière scène : sous ce seuil, ce n'est que la queue du fichier.
const FINAL_OUTRO_MIN_MS: f64 = 30_000.0;
/// On arrive une seconde avant la scène : jamais après son début.
const LANDING_LEAD_MS: f64 = 1_000.0;
/// Le défilement doit continuer au moins ça au-delà d'une fin de fournisseur pour la démentir.
const CRAWL_OUTLIVES_MS: f64 = 10_000.0;
/// Une « scène » de fournisseur qui commence à ça de l'aperçu, ou dedans, EST l'aperçu.
const PREVIEW_SLACK_MS: f64 = 20_000.0;

/// Les génériques que le verdict dessine autour de ses scènes.
pub fn tail_outros(verdict: &TailVerdict, runtime_ms: f64) -> Vec<RawSegmentBounds> {
    let source = if verdict.audio {
        SegmentSource::Audio
    } else {
        SegmentSource::Frames
    };
    let mut out = Vec::new();
    let mut cursor = verdict.credits_start_ms;
    for scene in &verdict.scenes {
        if scene.start_ms - cursor >= TAIL_OUTRO_MIN_MS {
            out.push(RawSegmentBounds {
                start_ms: cursor,
                end_ms: scene.start_ms - LANDING_LEAD_MS,
                source,
            });
        }
        cursor = js_max(cursor, scene.end_ms);
    }
    if runtime_ms - cursor >= FINAL_OUTRO_MIN_MS {
        out.push(RawSegmentBounds {
            start_ms: cursor,
            end_ms: runtime_ms,
            source,
        });
    }
    out
}

/// Verse le verdict dans les bornes résolues (voir l'en-tête). Seul l'Outro est touché.
pub fn apply_tail_verdict(bounds: &mut SegmentBoundsByType, verdict: Option<&TailVerdict>, runtime_ms: f64) {
    let Some(verdict) = verdict else {
        return;
    };
    if runtime_ms <= 0.0 {
        return;
    }
    let outros = tail_outros(verdict, runtime_ms);
    if outros.is_empty() {
        return;
    }
    let last = bounds
        .get(SegmentType::Outro)
        .and_then(|existing| existing.last().copied());
    let Some(last) = last.filter(|_| verdict.scenes.is_empty() && verdict.overrides != Some(true)) else {
        bounds.set(SegmentType::Outro, outros);
        return;
    };
    let claims_scene = runtime_ms - last.end_ms >= POST_CREDITS_MIN_MS;
    // Démentie seulement si la « scène » tombe EN PLEIN défilement : une fin de
    // fournisseur posée avant le défilement peut précéder une vraie scène
    // mi-générique que l'analyse n'a pas su voir (« Daredevil : Born Again »).
    let in_crawl = verdict
        .crawl
        .is_some_and(|crawl| crawl[0] <= last.end_ms && crawl[1] > last.end_ms + CRAWL_OUTLIVES_MS);
    // … ou si elle est l'aperçu du prochain épisode (One Piece : le marqueur s'arrête juste avant lui).
    let into_preview = verdict
        .preview
        .is_some_and(|preview| last.end_ms >= preview[0] - PREVIEW_SLACK_MS && last.end_ms < preview[1]);
    if claims_scene && (in_crawl || into_preview) {
        bounds.set(SegmentType::Outro, outros);
    }
}
