//! L'allégé pris SEGMENT PAR SEGMENT : son plan sur le disque, l'étape
//! suivante, la reprise au premier segment qui manque, l'assemblage.
//!
//! À côté du fichier final vit un dossier de travail, `<final>.hls/` :
//!
//! ```text
//! plan.json     la liste des segments, telle que Jellyfin l'a rendue
//! init.mp4      le segment d'initialisation (fMP4)
//! 000000.m4s …  les segments, un fichier chacun
//! ```
//!
//! Un segment n'existe sous son nom qu'ENTIER (le pilote écrit un `.part`,
//! la politique le renomme) : ce qui est sur le disque est donc sûr, et la
//! reprise repart du premier segment absent. Tous là : on les assemble dans
//! `<final>.part`, promu comme n'importe quel transfert — le résultat est le
//! MP4 fragmenté que rend aussi le transcodage progressif, que la
//! finalisation native remuxe ensuite.

use serde::{Deserialize, Serialize};

use super::fmp4::video_start_seconds;
use super::hls::{HlsMediaPlaylist, HlsSegment, resolve_uri};
use crate::offline::engine::files::{FileStore, FsError, FsResult};

/// Le plan d'un allégé en cours, écrit dans son dossier de travail.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LightPlan {
    pub version: u32,
    /// L'adresse de la liste (sans jeton : il voyage en en-tête).
    pub playlist_url: String,
    pub init_uri: Option<String>,
    pub segments: Vec<HlsSegment>,
    /// Voir `light::resumes_at_segment` : faux, toute reprise repart de zéro.
    pub resumes_at_segment: bool,
    /// La session de transcodage, pour l'arrêter à toute sortie.
    pub play_session_id: String,
    pub device_id: String,
}

const PLAN_VERSION: u32 = 1;

impl LightPlan {
    pub fn new(
        playlist_url: &str,
        playlist: HlsMediaPlaylist,
        resumes_at_segment: bool,
        play_session_id: &str,
        device_id: &str,
    ) -> Self {
        Self {
            version: PLAN_VERSION,
            playlist_url: playlist_url.to_owned(),
            init_uri: playlist.init_uri,
            segments: playlist.segments,
            resumes_at_segment,
            play_session_id: play_session_id.to_owned(),
            device_id: device_id.to_owned(),
        }
    }

    /// L'adresse à demander pour cette pièce.
    pub fn url(&self, piece: Piece) -> Option<String> {
        let uri = match piece {
            Piece::Init => self.init_uri.as_deref(),
            Piece::Segment(index) => self.segments.get(index).map(|segment| segment.uri.as_str()),
        }?;
        Some(resolve_uri(&self.playlist_url, uri))
    }
}

/// Une pièce de l'allégé : le segment d'initialisation, ou le segment n.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    Init,
    Segment(usize),
}

/// Ce qu'il reste à faire, dans l'ordre.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LightStep {
    /// Pas de plan : demander la liste à Jellyfin.
    Plan,
    /// Tirer cette pièce.
    Fetch(Piece),
    /// Tout est là : assembler.
    Assemble,
}

pub fn work_dir(final_path: &str) -> String {
    format!("{final_path}.hls")
}

fn plan_path(files: &dyn FileStore, final_path: &str) -> String {
    files.join(&[&work_dir(final_path), "plan.json"])
}

/// Le fichier d'une pièce, dans le dossier de travail.
pub fn piece_path(files: &dyn FileStore, final_path: &str, piece: Piece) -> String {
    let name = match piece {
        Piece::Init => "init.mp4".to_owned(),
        Piece::Segment(index) => format!("{index:06}.m4s"),
    };
    files.join(&[&work_dir(final_path), &name])
}

pub fn save_plan(files: &dyn FileStore, final_path: &str, plan: &LightPlan) -> FsResult<()> {
    files.mkdirp(&work_dir(final_path))?;
    let json = serde_json::to_vec(plan).map_err(|_| FsError::Other)?;
    files.write_bytes(&plan_path(files, final_path), &json)
}

/// Le plan laissé par un essai précédent ; absent, illisible ou d'une autre
/// version : rien (on redemandera la liste).
pub fn load_plan(files: &dyn FileStore, final_path: &str) -> Option<LightPlan> {
    let bytes = files.read_bytes(&plan_path(files, final_path)).ok()?;
    serde_json::from_slice::<LightPlan>(&bytes)
        .ok()
        .filter(|plan| plan.version == PLAN_VERSION && !plan.segments.is_empty())
}

/// Jette le dossier de travail (annulation, ou reprise qui repart de zéro).
pub fn discard_work(files: &dyn FileStore, final_path: &str) {
    let _ = files.remove_tree(&work_dir(final_path));
}

/// Au (re)départ d'un essai : le plan à reprendre, s'il se reprend. Un plan
/// qui ne se reprend pas au segment (`pmax`) est jeté avec ce qu'il a reçu.
pub fn resume_plan(files: &dyn FileStore, final_path: &str) -> Option<LightPlan> {
    let plan = load_plan(files, final_path);
    if plan.as_ref().is_some_and(|plan| plan.resumes_at_segment) {
        return plan;
    }
    discard_work(files, final_path);
    None
}

fn present(files: &dyn FileStore, final_path: &str, piece: Piece) -> bool {
    files
        .size(&piece_path(files, final_path, piece))
        .is_some_and(|size| size > 0)
}

/// L'étape suivante : la première pièce qui manque, dans l'ordre.
pub fn next_step(files: &dyn FileStore, final_path: &str, plan: Option<&LightPlan>) -> LightStep {
    let Some(plan) = plan else {
        return LightStep::Plan;
    };
    if plan.init_uri.is_some() && !present(files, final_path, Piece::Init) {
        return LightStep::Fetch(Piece::Init);
    }
    (0..plan.segments.len())
        .map(Piece::Segment)
        .find(|piece| !present(files, final_path, *piece))
        .map_or(LightStep::Assemble, LightStep::Fetch)
}

/// L'écart toléré entre l'heure dite par la liste et celle du segment : moins
/// d'une image. Les écarts mesurés d'un transcodage relancé sont d'une seconde.
const SEAM_TOLERANCE_S: f64 = 0.02;

/// Le segment `index`, tout juste REPRIS, commence-t-il à l'heure que dit la
/// liste ? Tant que le même transcodage vit chez Jellyfin, oui ; relancé, il
/// repart de l'image clé d'avant la frontière (mesuré : `fmp4.rs`) et le
/// raccord porterait des images en double. Illisible : on ne suppose rien.
pub fn starts_on_time(files: &dyn FileStore, final_path: &str, plan: &LightPlan, index: usize) -> bool {
    let (Ok(init), Ok(segment)) = (
        files.read_bytes(&piece_path(files, final_path, Piece::Init)),
        files.read_bytes(&piece_path(files, final_path, Piece::Segment(index))),
    ) else {
        return false;
    };
    let expected: f64 = plan.segments.iter().take(index).map(|segment| segment.duration_s).sum();
    video_start_seconds(&init, &segment).is_some_and(|start| (start - expected).abs() <= SEAM_TOLERANCE_S)
}

/// Les octets déjà reçus : les pièces entières du dossier de travail.
pub fn bytes_received(files: &dyn FileStore, final_path: &str) -> i64 {
    let dir = work_dir(final_path);
    files
        .list_files(&dir)
        .iter()
        .filter(|name| name.ends_with(".m4s") || name.as_str() == "init.mp4")
        .filter_map(|name| files.size(&files.join(&[&dir, name])))
        .sum()
}

/// Assemble les pièces, dans l'ordre, dans `<final>.part`, puis le promeut.
/// Rend la taille finale. Le dossier de travail part ENSUITE : un assemblage
/// interrompu se rejoue sans rien redemander.
pub fn assemble(files: &dyn FileStore, final_path: &str, plan: &LightPlan) -> FsResult<i64> {
    let part = format!("{final_path}.part");
    files.remove(&part)?;
    let pieces = plan
        .init_uri
        .iter()
        .map(|_| Piece::Init)
        .chain((0..plan.segments.len()).map(Piece::Segment));
    for piece in pieces {
        let bytes = files.read_bytes(&piece_path(files, final_path, piece))?;
        files.append_bytes(&part, &bytes)?;
    }
    let size = files.size(&part).filter(|size| *size > 0).ok_or(FsError::Other)?;
    files.rename(&part, final_path)?;
    discard_work(files, final_path);
    Ok(size)
}
