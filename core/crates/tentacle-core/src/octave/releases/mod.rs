//! LES SORTIES IMPORTÉES — des albums qu'aucun catalogue n'a, que le compte fait entrer par un LIEN (Bandcamp) ou par ses
//! FICHIERS : point `releases` de l'extension de musique (contrat : `packages/shared/src/music/musicReleases.ts`). Le moteur
//! trie, envoie, reprend, suit ; il lit les fichiers lui-même, par leur adresse, une tranche à la fois.

mod fill;
mod items;
pub mod library;
pub(in crate::octave) mod model;
mod requests;
#[cfg(test)]
mod rules_tests;
mod run;
mod send;
mod state;
#[cfg(test)]
mod tests;
mod view;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;
use crate::octave::extension::MusicProvider;
use crate::octave::extension::provider::read_extension;
use crate::octave::rows;
use fill::{Into, IntoTarget};
use requests::Routes;
use state::{Flow, Releases, change};

pub use model::{LocalFile, Lot, ReleaseLink};
pub(crate) use state::forget;
pub use view::ReleasesView;

const NO_EXTENSION: Refusal = Refusal("octave_not_available");

/// Une question sans réseau, posée pendant qu'on choisit ou qu'on colle.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveReleaseRule")]
pub enum ReleaseRule {
    /// Ce qui part d'un choix de fichiers.
    Lot { files: Vec<LocalFile> },
    /// Le lien de sortie d'un texte.
    Link { text: String },
}

#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "op", rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveReleaseRuled")]
pub enum ReleaseRuled {
    Lot { lot: Lot },
    Link { link: Option<ReleaseLink> },
}

/// Un geste sur l'import.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveReleaseAct")]
pub enum ReleaseAct {
    Link {
        url: String,
    },
    /// `into` : la playlist où ces titres entrent, une fois arrivés.
    Files {
        files: Vec<LocalFile>,
        /// Le nom d'album des fichiers qui n'en ont pas.
        #[serde(default)]
        #[ts(optional)]
        album_hint: Option<String>,
        #[serde(default)]
        #[ts(optional)]
        into: Option<IntoTarget>,
    },
    /// Un album (de la bibliothèque ou d'une extension) dans une playlist.
    Album {
        #[ts(type = "Record<string, unknown>")]
        album: Value,
        into: IntoTarget,
    },
    /// Un envoi en pause repart d'où le serveur en est.
    Resume,
    Cancel,
    /// Fini ou refusé : la feuille se vide.
    Clear,
}

/// Ce que l'app peut offrir, et où en est l'import.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveReleasesTold")]
pub struct ReleasesTold {
    /// `bandcamp`, `files` ; aucune : pas d'entrée « Importer ».
    pub sources: Vec<String>,
    /// Des fichiers peuvent entrer dans une playlist.
    pub files_into: bool,
    pub now: ReleasesView,
}

pub fn rule(context: &CoreContext, ask: ReleaseRule) -> ReleaseRuled {
    match ask {
        ReleaseRule::Lot { files } => ReleaseRuled::Lot {
            lot: model::pick_lot(files, &context.net.language().unwrap_or_default()),
        },
        ReleaseRule::Link { text } => ReleaseRuled::Link {
            link: model::recognize_link(&text),
        },
    }
}

fn sources_of(provider: &MusicProvider) -> Vec<String> {
    let declared = provider.music.get("releases").and(provider.music.get("releaseSources"));
    let list = declared.and_then(Value::as_array).into_iter().flatten();
    list.filter_map(Value::as_str).map(str::to_owned).collect()
}

pub async fn releases(context: &CoreContext) -> Result<ReleasesTold, Refusal> {
    let provider = read_extension(context).await?;
    let sources = provider.as_ref().map(sources_of).unwrap_or_default();
    let adds = provider.is_some_and(|provider| provider.music.contains_key("playlistAdd"));
    Ok(ReleasesTold {
        files_into: adds && sources.iter().any(|source| source == "files"),
        sources,
        now: view::view_of(context),
    })
}

/// « Vos imports » : les albums importés par ce compte, prêts à dessiner ; aucun : l'extension n'en tient pas.
pub async fn shelf(context: &CoreContext) -> Result<Vec<Value>, Refusal> {
    let Some(routes) = read_extension(context)
        .await?
        .and_then(|provider| Routes::of(context, &provider))
    else {
        return Ok(Vec::new());
    };
    let list = routes.list().await.map_err(|_| Refusal("server_error"))?;
    let mut albums = list["albums"].as_array().cloned().unwrap_or_default();
    for album in &mut albums {
        rows::dress_again(context, album);
    }
    Ok(albums)
}

/// L'envoi, puis la playlist s'il y en a une.
async fn send(context: CoreContext, routes: Routes, resumed: Option<Value>) {
    let (files, hint, target) =
        context.read_state(|state: &Releases| (state.files.clone(), state.album_hint.clone(), state.target.clone()));
    let flow = run::files(&context, &routes, &files, hint.as_deref(), resumed).await;
    let flow = run::finish(&context, flow);
    if let Some(target) = target {
        fill::after_files(&context, flow, &target).await;
    }
}

/// Fait un geste ; `false` : un import travaille déjà, ou il n'y a rien à reprendre.
pub async fn act(context: &CoreContext, act: ReleaseAct) -> Result<bool, Refusal> {
    match act {
        ReleaseAct::Cancel => cancel(context).await,
        ReleaseAct::Clear => change(context, |state| {
            state.flow = state.flow.take().filter(|flow| !flow.ended());
            state.into = state.into.take().filter(|into| !into.ended());
        }),
        ReleaseAct::Album { album, into } => {
            let provider = read_extension(context).await.ok().flatten();
            let adds = provider.filter(|provider| provider.music.contains_key("playlistAdd"));
            let started = begin(context, |state| {
                let label = album["title"].as_str().map(str::to_owned);
                state.into = Some(Into::at("album", "filling", label));
            });
            if !started {
                return Ok(false);
            }
            let work = context.clone();
            launch(context, async move {
                let plugin = adds.as_ref().map(|provider| provider.plugin_id.as_str());
                fill::album(&work, &album, &into, plugin).await;
            });
        }
        ReleaseAct::Link { url } => {
            let routes = routes_of(context).await?;
            if !begin(context, |state| {
                state.flow = Some(Flow::starting("bandcamp"));
                (state.into, state.target) = (None, None);
            }) {
                return Ok(false);
            }
            let work = context.clone();
            launch(context, async move {
                let flow = run::link(&work, &routes, &url).await;
                run::finish(&work, flow);
            });
        }
        ReleaseAct::Files {
            files,
            album_hint,
            into,
        } => {
            let routes = routes_of(context).await?;
            if !begin(context, |state| {
                state.flow = Some(Flow::starting("files"));
                state.into = into.is_some().then(|| Into::at("files", "files", album_hint.clone()));
                (state.files, state.album_hint, state.target) = (files, album_hint, into);
            }) {
                return Ok(false);
            }
            launch(context, send(context.clone(), routes, None));
        }
        ReleaseAct::Resume => {
            let routes = routes_of(context).await?;
            let mut resumed = None;
            let started = begin(context, |state| {
                let paused = state.flow.as_mut().filter(|flow| flow.phase == "paused");
                resumed = paused.and_then(|flow| {
                    flow.phase = "sending";
                    flow.job.clone()
                });
                if resumed.is_some() && state.into.is_some() {
                    state.into = Some(Into::at("files", "files", None));
                }
            });
            if !started || resumed.is_none() {
                return Ok(false);
            }
            launch(context, send(context.clone(), routes, resumed));
        }
    }
    Ok(true)
}

async fn routes_of(context: &CoreContext) -> Result<Routes, Refusal> {
    let provider = read_extension(context).await?.ok_or(NO_EXTENSION)?;
    Routes::of(context, &provider).ok_or(NO_EXTENSION)
}

/// Prend la main si rien ne travaille.
fn begin(context: &CoreContext, start: impl FnOnce(&mut Releases)) -> bool {
    if context.read_state(Releases::busy) {
        return false;
    }
    change(context, start);
    true
}

fn launch(context: &CoreContext, work: impl Future<Output = ()> + 'static) {
    let task = context.tasks.spawn(work);
    context.with_state(|state: &mut Releases| state.task = Some(task));
}

async fn cancel(context: &CoreContext) {
    let (task, job) = context.with_state(|state: &mut Releases| {
        (
            state.task.take(),
            state.flow.as_ref().and_then(Flow::job_id).map(str::to_owned),
        )
    });
    if let Some(task) = task {
        task.cancel();
    }
    change(context, |state| *state = Releases::default());
    // Ce qui n'est pas encore lu ne le sera pas.
    if let (Some(job), Ok(routes)) = (job, routes_of(context).await) {
        routes.cancel(&job).await;
    }
}
