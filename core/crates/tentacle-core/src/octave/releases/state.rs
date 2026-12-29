//! L'import en cours, tenu par le moteur : UN à la fois. Refermer la feuille, changer de page, tourner le téléphone n'y
//! changent rien ; l'app le relit par `octave.releases`, et suit ses pas par `octave.releasesChanged`.

use serde_json::Value;

use super::fill::{Into, IntoTarget};
use super::model::LocalFile;
use super::view::view_of;
use crate::context::CoreContext;
use crate::door::Event;
use crate::host::TaskHandle;
use crate::octave::OctaveEvent;

/// Où en est l'envoi d'une sortie.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Flow {
    /// `starting` · `sending` · `reading` · `paused` · `done` · `failed`.
    pub phase: &'static str,
    /// `bandcamp` ou `files`.
    pub source: &'static str,
    /// L'import, tel que l'extension le dit.
    pub job: Option<Value>,
    pub sent: u64,
    pub total: u64,
    /// Le fichier qui part.
    pub sending: Option<usize>,
    pub refusal: Option<String>,
}

impl Flow {
    pub fn starting(source: &'static str) -> Self {
        Self {
            phase: "starting",
            source,
            job: None,
            sent: 0,
            total: 0,
            sending: None,
            refusal: None,
        }
    }

    pub fn failed(self, refusal: &str) -> Self {
        Self {
            phase: "failed",
            sending: None,
            refusal: Some(refusal.to_owned()),
            ..self
        }
    }

    pub fn running(&self) -> bool {
        matches!(self.phase, "starting" | "sending" | "reading")
    }

    pub fn ended(&self) -> bool {
        matches!(self.phase, "done" | "failed")
    }

    pub fn job_id(&self) -> Option<&str> {
        self.job.as_ref()?["jobId"].as_str()
    }
}

#[derive(Default)]
pub(super) struct Releases {
    pub flow: Option<Flow>,
    /// Ce qu'il faut pour reprendre : les fichiers, dans l'ordre du lot.
    pub files: Vec<LocalFile>,
    pub album_hint: Option<String>,
    /// Une musique qui entre dans une playlist, et où.
    pub into: Option<Into>,
    pub target: Option<IntoTarget>,
    pub task: Option<TaskHandle>,
}

impl Releases {
    /// Quelque chose travaille : un second import attend son tour.
    pub fn busy(&self) -> bool {
        self.flow.as_ref().is_some_and(Flow::running) || self.into.as_ref().is_some_and(Into::running)
    }
}

/// Change l'import en cours, et le dit.
pub(super) fn change(context: &CoreContext, change: impl FnOnce(&mut Releases)) {
    context.with_state(change);
    let view = view_of(context);
    context
        .events
        .emit(&Event::Octave(OctaveEvent::ReleasesChanged { view: Box::new(view) }));
}

pub(super) fn set_flow(context: &CoreContext, flow: Flow) {
    change(context, |state| state.flow = Some(flow));
}

/// Une autre séance : ses fichiers ne partent pas au nom du compte suivant.
pub(crate) fn forget(context: &CoreContext) {
    if context.read_state(|state: &Releases| state.flow.is_none() && state.into.is_none()) {
        return;
    }
    if let Some(task) = context.with_state(|state: &mut Releases| state.task.take()) {
        task.cancel();
    }
    change(context, |state| *state = Releases::default());
}
