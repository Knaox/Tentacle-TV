//! Les gestes de la page Métadonnées : tester, enregistrer, retirer la clé ; enregistrer le pays ;
//! AlloCiné. Chaque geste s'enregistre SEUL (plus de bouton commun) puis la page se relit.
use gpui::{App, AppContext, Context, Window};
use tentacle_client::{AdminAnswer, AdminIntent, AdminMetadataAction, AdminMetadataNotice, Refused};
use tentacle_gpui_kit::components::{modal, toast};
use tentacle_gpui_kit::{engine, t};

use super::MetadataPage;

/// Ce qu'un geste a rendu : l'avis à dire (`None` : réussi sans phrase), ou le refus du moteur.
type Outcome = Result<Option<AdminMetadataNotice>, Refused>;

impl MetadataPage {
    /// Une frappe : le verdict d'avant ne vaut plus, l'indice se redemande.
    pub(super) fn key_changed(&mut self, cx: &mut Context<Self>) {
        self.form_notice = None;
        let key = self.key.read(cx).value().to_string();
        let client = engine::client(cx);
        cx.spawn(async move |page, cx| {
            let hint = match client.ask(AdminIntent::TmdbKeyHint { key }).await {
                Ok(AdminAnswer::TmdbKeyHint(hint)) => hint,
                _ => None,
            };
            let _ = page.update(cx, |page, cx| {
                page.hint = hint;
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn run(
        &mut self,
        gesture: &'static str,
        action: AdminMetadataAction,
        cx: &mut Context<Self>,
        done: impl FnOnce(&mut Self, Outcome, &mut Context<Self>) + 'static,
    ) {
        if self.busy.is_some() {
            return;
        }
        self.busy = Some(gesture);
        let client = engine::client(cx);
        cx.spawn(async move |page, cx| {
            let outcome = match client.ask(AdminIntent::MetadataAction { action }).await {
                Ok(AdminAnswer::MetadataAction(notice)) => Ok(notice),
                Ok(_) => Err(Refused::internal()),
                Err(refused) => Err(refused),
            };
            let _ = page.update(cx, |page, cx| {
                page.busy = None;
                done(page, outcome, cx);
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn typed_key(&self, cx: &App) -> String {
        self.key.read(cx).value().trim().to_owned()
    }

    pub(super) fn test_key(&mut self, cx: &mut Context<Self>) {
        let key = self.typed_key(cx);
        if key.is_empty() {
            return;
        }
        self.form_notice = None;
        self.run(
            "test",
            AdminMetadataAction::TestKey { key: Some(key) },
            cx,
            |page, outcome, _| {
                page.form_notice = outcome.ok().flatten();
            },
        );
    }

    pub(super) fn test_saved(&mut self, cx: &mut Context<Self>) {
        self.saved_notice = None;
        self.run(
            "testSaved",
            AdminMetadataAction::TestKey { key: None },
            cx,
            |page, outcome, _| {
                page.saved_notice = outcome.ok().flatten();
            },
        );
    }

    pub(super) fn save_key(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let key = self.typed_key(cx);
        if key.is_empty() {
            return;
        }
        self.form_notice = None;
        let window_handle = window.window_handle();
        self.run(
            "save",
            AdminMetadataAction::SaveKey { key },
            cx,
            move |page, outcome, cx| match outcome {
                Ok(None) => {
                    toast::show(cx, t!("adminMetadata:keySavedToast"));
                    page.editing = false;
                    page.saved_notice = None;
                    page.hint = None;
                    let state = page.key.clone();
                    let _ = window_handle.update(cx, |_, window, cx| {
                        state.update(cx, |state, cx| state.set_value("", window, cx));
                    });
                    page.reload(cx);
                }
                Ok(Some(notice)) => page.form_notice = Some(notice),
                Err(_) => {
                    page.form_notice = Some(AdminMetadataNotice {
                        tone: "error".to_owned(),
                        key: "saveFailed".to_owned(),
                    })
                }
            },
        );
    }

    pub(super) fn start_replace(&mut self, cx: &mut Context<Self>) {
        self.saved_notice = None;
        self.editing = true;
        cx.notify();
    }

    pub(super) fn cancel_replace(&mut self, cx: &mut Context<Self>) {
        self.editing = false;
        self.form_notice = None;
        cx.notify();
    }

    /// « Retirer » : confirmé d'abord — il éteint les recommandations de tout le monde.
    pub(super) fn confirm_remove(&mut self, cx: &mut Context<Self>) {
        let weak = cx.entity().downgrade();
        modal::open(cx, 400.0, move |_, cx| {
            cx.new(|_| crate::confirm::Confirm {
                title: t!("adminMetadata:removeConfirmTitle"),
                body: t!("adminMetadata:removeConfirmMessage"),
                confirm: t!("adminMetadata:removeConfirm"),
                on_confirm: Box::new(move |cx: &mut App| {
                    let _ = weak.update(cx, |page, cx| page.remove_key(cx));
                }),
            })
            .into()
        });
    }

    fn remove_key(&mut self, cx: &mut Context<Self>) {
        let action = AdminMetadataAction::SaveKey { key: String::new() };
        self.run("remove", action, cx, |page, outcome, cx| {
            if matches!(outcome, Ok(None)) {
                page.editing = false;
                page.saved_notice = None;
                toast::show(cx, t!("adminMetadata:keyRemovedToast"));
                page.reload(cx);
            } else {
                toast::failed(cx, t!("adminMetadata:removeFailed"));
            }
        });
    }

    pub(super) fn save_region(&mut self, cx: &mut Context<Self>) {
        let Some(region) = self.draft.clone() else {
            return;
        };
        let name = self
            .page
            .get()
            .and_then(|data| data.countries.iter().find(|option| option.code == region))
            .map_or_else(|| region.clone(), |option| option.name.clone());
        self.region_failed = false;
        self.run(
            "region",
            AdminMetadataAction::SaveRegion { region },
            cx,
            move |page, outcome, cx| {
                if matches!(outcome, Ok(None)) {
                    page.draft = None;
                    toast::show(cx, t!("adminMetadata:regionSavedToast", country = name));
                    page.reload(cx);
                } else {
                    page.region_failed = true;
                }
            },
        );
    }

    pub(super) fn set_allocine(&mut self, enabled: bool, cx: &mut Context<Self>) {
        self.allocine_failed = false;
        self.allocine_moved = true;
        // Le geste se voit tout de suite ; la relecture confirme.
        if let Some(mut data) = self.page.get().cloned() {
            if let Some(trailers) = data.trailers.as_mut() {
                trailers.allocine = enabled;
            }
            self.page.set(data);
        }
        self.run(
            "allocine",
            AdminMetadataAction::SetAllocine { enabled },
            cx,
            |page, outcome, cx| {
                page.allocine_failed = !matches!(outcome, Ok(None));
                page.reload(cx);
            },
        );
    }
}
