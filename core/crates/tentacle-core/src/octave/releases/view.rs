//! L'IMPORT TEL QU'IL SE MONTRE (`octave.releases`, `octave.releasesChanged`) : la phase, l'avancée, chaque fichier, l'album
//! dès qu'il est lu. L'écran n'a que ses mots à y mettre.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::fill::Into;
use super::model::{arrival, count_of, fraction, size_label};
use super::state::{Flow, Releases};
use crate::context::CoreContext;
use crate::octave::rows;
use crate::wire::FixedStr;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/", rename = "OctaveReleaseFileView")]
pub struct FileView {
    pub id: String,
    pub name: String,
    /// `waiting` · `receiving` · `read` · `duplicate` · `refused`.
    pub state: String,
    pub refusal: Option<String>,
}

/// Le fichier qui part : le combientième, sur combien.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/", rename = "OctaveReleaseSending")]
pub struct SendingView {
    pub name: String,
    pub index: usize,
    pub total: usize,
}

/// « 12 Mo », sur « 48 Mo ».
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export, export_to = "octave/", rename = "OctaveReleaseBytes")]
pub struct BytesView {
    pub sent: String,
    pub total: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveReleaseView")]
pub struct ReleaseView {
    /// `starting` · `sending` · `reading` · `paused` · `done` · `failed`.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub phase: FixedStr,
    /// `bandcamp` ou `files`.
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub source: FixedStr,
    /// De 0 à 1.
    pub fraction: f64,
    pub refusal: Option<String>,
    pub sending: Option<SendingView>,
    /// Des fichiers : ce qui est parti.
    pub bytes: Option<BytesView>,
    pub files: Vec<FileView>,
    /// Où mener : l'album, dès qu'il est lu, sa pochette prête.
    #[ts(type = "Record<string, unknown> | null")]
    pub album: Option<Value>,
    /// Combien d'albums l'import a faits.
    pub albums: usize,
    /// Des fichiers déjà importés, et ceux qui n'ont pas pu l'être.
    pub duplicates: usize,
    pub refused: usize,
}

/// L'envoi d'une sortie, et la playlist où elle entre.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveReleasesView")]
pub struct ReleasesView {
    pub release: Option<ReleaseView>,
    pub into: Option<Into>,
}

fn file_view(file: &Value) -> FileView {
    let text = |field: &str| file[field].as_str().unwrap_or_default().to_owned();
    FileView {
        id: text("uploadId"),
        name: text("name"),
        state: text("state"),
        refusal: file["refusal"].as_str().map(str::to_owned),
    }
}

fn release_view(context: &CoreContext, flow: &Flow, lang: &str) -> ReleaseView {
    let nothing = Value::Null;
    let job = flow.job.as_ref().unwrap_or(&nothing);
    let files: Vec<FileView> = job["files"].as_array().into_iter().flatten().map(file_view).collect();
    let sending = flow.sending.and_then(|at| {
        Some(SendingView {
            name: files.get(at)?.name.clone(),
            index: at + 1,
            total: files.len(),
        })
    });
    ReleaseView {
        phase: flow.phase,
        source: flow.source,
        fraction: fraction(flow.job.as_ref(), flow.sent, flow.total),
        refusal: flow.refusal.clone(),
        sending,
        bytes: (flow.total > 0).then(|| BytesView {
            sent: size_label(flow.sent, lang),
            total: size_label(flow.total, lang),
        }),
        files,
        album: arrival(job).cloned().map(|mut album| {
            rows::dress_again(context, &mut album);
            album
        }),
        albums: job["albums"].as_array().map_or(0, Vec::len),
        duplicates: count_of(job, "duplicate"),
        refused: count_of(job, "refused"),
    }
}

pub(super) fn view_of(context: &CoreContext) -> ReleasesView {
    let lang = context.net.language().unwrap_or_default();
    let (flow, into) = context.read_state(|state: &Releases| (state.flow.clone(), state.into.clone()));
    ReleasesView {
        release: flow.map(|flow| release_view(context, &flow, &lang)),
        into,
    }
}
