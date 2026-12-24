//! LE DÉROULÉ d'une suppression — `useLibraryDeletion` : il vit dans la PAGE, pas dans le dialogue.
//! La modale du kit se referme à Échap ou au voile ; une suppression lancée continue alors au moteur,
//! et la page apprend quand même ce qui est parti (la grille, le nombre, la sélection). Le dialogue ne
//! fait que lire cet état (`dialog.rs`). La progression arrive par l'évènement du moteur
//! (`DeletionProgress`), lot après lot.
use gpui::Context;
use tentacle_client::{DeletableEntry, DeletionAnswer, DeletionIntent, DeletionSummary, Event, LibraryEvent};
use tentacle_gpui_kit::components::modal;
use tentacle_gpui_kit::engine;

use super::{DeletionHost, DeletionOps};
use super::{deletion, dialog::DeleteDialog};

/// Où en est la suppression ouverte dans le dialogue.
#[derive(Clone)]
pub enum RunView {
    Running {
        total: usize,
        processed: usize,
        stopping: bool,
    },
    Done(DeletionSummary),
}

pub(crate) trait DeletionRun: DeletionHost {
    /// « Supprimer… » : les titres cochés sont FIGÉS à l'ouverture (la sélection s'élague pendant la
    /// suppression), puis la confirmation s'ouvre.
    fn open_confirmation(&mut self, _: &mut gpui::Window, cx: &mut Context<Self>) {
        let entries = self.deletion_mut().selected_entries();
        if entries.is_empty() {
            return;
        }
        self.deletion_mut().frozen = entries;
        self.deletion_mut().run = None;
        let page = cx.entity();
        modal::open(cx, super::dialog::WIDTH, move |_, cx| {
            gpui::AppContext::new(cx, |cx| DeleteDialog::new(page, cx)).into()
        });
    }

    fn frozen(&self) -> &[DeletableEntry] {
        &self.deletion().frozen
    }

    fn run_view(&self) -> Option<&RunView> {
        self.deletion().run.as_ref()
    }

    /// Supprime ces titres (la confirmation, ou « Réessayer ces titres »), lot après lot.
    fn run_deletion(&mut self, ids: Vec<String>, cx: &mut Context<Self>) {
        if ids.is_empty() || matches!(self.deletion_mut().run, Some(RunView::Running { .. })) {
            return;
        }
        self.deletion_mut().run = Some(RunView::Running {
            total: ids.len(),
            processed: 0,
            stopping: false,
        });
        self.deletion_mut()._progress = Some(engine::on_event(cx, |page: &mut Self, event, cx| {
            if let Event::Library(LibraryEvent::DeletionProgress {
                total,
                processed,
                stopping,
                ..
            }) = event
                && let Some(RunView::Running { .. }) = page.deletion_mut().run
            {
                page.deletion_mut().run = Some(RunView::Running {
                    total: *total,
                    processed: *processed,
                    stopping: *stopping,
                });
                cx.notify();
            }
        }));
        cx.notify();
        let client = engine::client(cx);
        cx.spawn(async move |page, cx| {
            let answer = deletion(&client, DeletionIntent::Run { ids: Some(ids.clone()) }).await;
            let _ = page.update(cx, |page, cx| {
                page.deletion_mut()._progress = None;
                let summary = match answer {
                    Ok(DeletionAnswer::Run(summary)) => summary,
                    // Un refus de la porte : rien n'est parti, tout est à retenter.
                    _ => DeletionSummary {
                        failed: ids,
                        ..DeletionSummary::default()
                    },
                };
                page.forget_removed(&summary.removed, cx);
                page.deletion_mut().run = Some(RunView::Done(summary));
                cx.notify();
            });
        })
        .detach();
    }

    /// « Arrêter » : la suppression s'arrête avant son prochain lot.
    fn stop_deletion(&mut self, cx: &mut Context<Self>) {
        if let Some(RunView::Running { stopping, .. }) = &mut self.deletion_mut().run {
            *stopping = true;
        }
        cx.notify();
        let client = engine::client(cx);
        cx.spawn(async move |_, _| {
            let _ = deletion(&client, DeletionIntent::Stop {}).await;
        })
        .detach();
    }

    /// « Annuler », « Fermer » : jamais pendant la suppression. Sans aucun échec, le mode se referme
    /// avec le dialogue ; sinon il reste ouvert sur ce qui reste.
    fn close_confirmation(&mut self, cx: &mut Context<Self>) {
        let complete = match &self.deletion().run {
            Some(RunView::Running { .. }) => return,
            Some(RunView::Done(summary)) => {
                summary.forbidden.is_empty() && summary.failed.is_empty() && summary.skipped.is_empty()
            }
            None => false,
        };
        self.deletion_mut().run = None;
        modal::close(cx);
        if complete {
            self.exit_deletion(cx);
        }
        cx.notify();
    }
}

impl<V: DeletionHost> DeletionRun for V {}
