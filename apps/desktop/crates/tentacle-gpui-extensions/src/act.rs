//! Ce que fait un GESTE d'une vue — les huit du contrat. La requête d'un `call` part par le moteur
//! (`viewCall` : bornée à la racine de l'extension, réponse lue) ; le reste est une destination de
//! l'app : une page empilée, une feuille, une fiche, la lecture, le navigateur, le presse-papiers.
//! Aucune adresse d'extension n'est fabriquée ici.
//!
//! Un `call` dit « en cours » sur son bouton DANS L'IMAGE du clic (`running`), puis l'avis de
//! l'extension, puis ce qu'elle demande ensuite (`after`, `open`).
use std::collections::BTreeMap;

use gpui::{ClipboardItem, Context};
use tentacle_client::{
    Refused, ViewAction, ViewActionResult, ViewAfter, ViewDo, ViewOpenTarget, ViewPresentation, ViewValue,
};
use tentacle_gpui_kit::components::{modal, toast};
use tentacle_gpui_kit::route::{self, Route};
use tentacle_gpui_kit::{engine, t};

use crate::ask::{self, ViewAddress};
use crate::pane::{Pane, PaneKind};
use crate::{confirm, sheet, warm};

/// La clé d'un geste en vol : sa portée (la ligne, la case, la barre) et son identifiant.
pub fn run_key(scope: &str, action_id: &str) -> String {
    format!("{scope}/{action_id}")
}

impl Pane {
    /// Fait un geste : sa confirmation d'abord, s'il en demande une. `values` : ce que
    /// l'utilisateur a saisi ; `ids` : les éléments choisis (geste groupé).
    pub(crate) fn act(
        &mut self,
        action: &ViewAction,
        scope: &str,
        values: BTreeMap<String, ViewValue>,
        ids: Option<Vec<String>>,
        cx: &mut Context<Self>,
    ) {
        if action.disabled || self.running.contains(&run_key(scope, &action.id)) {
            return;
        }
        if self.ui.menu.take().is_some() {
            cx.notify();
        }
        if action.confirm.is_some() {
            confirm::open(cx.weak_entity(), action.clone(), scope.to_owned(), values, ids, cx);
            return;
        }
        self.run(action, scope, values, ids, cx);
    }

    /// Fait le geste, confirmé ou sans confirmation.
    pub(crate) fn run(
        &mut self,
        action: &ViewAction,
        scope: &str,
        values: BTreeMap<String, ViewValue>,
        ids: Option<Vec<String>>,
        cx: &mut Context<Self>,
    ) {
        match &action.action {
            ViewDo::Call { after, .. } => self.call(action, run_key(scope, &action.id), values, ids, *after, cx),
            ViewDo::View {
                path,
                params,
                presentation,
            } => self.open_view(path, params, *presentation, cx),
            ViewDo::State { set } => self.restate(set.clone(), cx),
            ViewDo::Open { target } => self.open_target(target, cx),
            ViewDo::Title { act, title } => self.title(action, scope, *act, title.clone(), cx),
            ViewDo::External { url } => cx.open_url(url),
            ViewDo::Copy { text } => {
                cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
                toast::show(cx, t!("extensionViews:copied"));
            }
            ViewDo::Refresh => self.refresh(cx),
        }
    }

    /// Ouvre une autre vue de l'extension : empilée dans la page, ou en feuille par-dessus tout.
    pub(crate) fn open_view(
        &mut self,
        path: &str,
        params: &BTreeMap<String, String>,
        presentation: ViewPresentation,
        cx: &mut Context<Self>,
    ) {
        let address = ViewAddress {
            plugin_id: self.address.plugin_id.clone(),
            path: path.to_owned(),
            state: params.clone(),
        };
        let me = cx.weak_entity();
        // Une feuille ouverte DEPUIS une feuille la remplace (avec son Retour) : jamais deux voiles
        // l'un sur l'autre — la fiche d'un titre ouverte depuis une autre fiche.
        let in_sheet = self.in_sheet(cx);
        let seed = self
            .seed_for(&address, cx)
            .filter(|_| in_sheet || presentation == ViewPresentation::Sheet);
        match presentation {
            ViewPresentation::Sheet if !in_sheet => sheet::open(address, Some(me), seed, cx),
            _ => {
                let _ = self.stack.update(cx, |stack, cx| stack.push(address, me, seed, cx));
            }
        }
    }

    /// Le pointeur s'arrête sur un élément dont ce geste ouvre une vue : elle se lit d'avance, et ce que sa feuille
    /// montrera dans l'image du clic se prépare.
    pub(crate) fn aim(&mut self, open: Option<&ViewAction>, cx: &mut Context<Self>) {
        let Some(ViewDo::View { path, params, .. }) = open.filter(|open| !open.disabled).map(|open| &open.action)
        else {
            return;
        };
        let address = ViewAddress {
            plugin_id: self.address.plugin_id.clone(),
            path: path.clone(),
            state: params.clone(),
        };
        let seed = self.seed_for(&address, cx);
        warm::aim(address, seed, cx);
    }

    /// Une destination de l'APP : une fiche, ou la page d'une extension (les feuilles se ferment).
    fn open_target(&mut self, target: &ViewOpenTarget, cx: &mut Context<Self>) {
        let route = match target {
            ViewOpenTarget::Item { id } => Route::from(format!("/media/{id}")),
            ViewOpenTarget::Page { path, params } => Route {
                path: path.clone(),
                query: params.iter().map(|(key, value)| (key.clone(), value.clone())).collect(),
                hash: String::new(),
            },
        };
        sheet::close_all(cx);
        route::navigate(route, cx);
    }

    fn call(
        &mut self,
        action: &ViewAction,
        key: String,
        values: BTreeMap<String, ViewValue>,
        ids: Option<Vec<String>>,
        after: ViewAfter,
        cx: &mut Context<Self>,
    ) {
        self.running.insert(key.clone());
        cx.notify();
        crate::trace::mark("call", &self.address.path, &action.id);
        let client = engine::client(cx);
        let (plugin_id, todo) = (self.address.plugin_id.clone(), action.action.clone());
        cx.spawn(async move |pane, cx| {
            let answer = ask::call(&client, plugin_id, todo, values, ids).await;
            let _ = pane.update(cx, |pane, cx| pane.called(&key, answer, after, cx));
        })
        .detach();
    }

    fn called(
        &mut self,
        key: &str,
        answer: Result<ViewActionResult, Refused>,
        after: ViewAfter,
        cx: &mut Context<Self>,
    ) {
        self.running.remove(key);
        cx.notify();
        crate::trace::mark(
            "called",
            &self.address.path,
            if answer.is_ok() { "réponse" } else { "refus" },
        );
        let Ok(result) = answer else {
            toast::failed(cx, t!("extensionViews:callFailed"));
            return;
        };
        match (&result.message, result.ok) {
            (Some(message), _) => toast::show(cx, message.clone()),
            (None, false) => toast::failed(cx, t!("extensionViews:callFailed")),
            (None, true) => {}
        }
        if !result.ok {
            // Refusé : un contrôle qui montrait déjà sa nouvelle valeur reprend celle de la vue.
            if key.starts_with("ctl:") {
                self.settle_fields(key, cx);
            }
            return;
        }
        let then = result.after.unwrap_or(after);
        crate::slots::refresh_badges(cx);
        // Un geste abouti a pu tout changer : la sélection ne vaut plus ; les champs reprennent la
        // vue, sauf après un essai (« Tester », `after: none`) qui ne change rien.
        self.ui.leave_selection();
        if then != ViewAfter::None {
            self.settle_fields(key, cx);
        }
        match then {
            ViewAfter::Refresh => self.refresh(cx),
            ViewAfter::Close => self.leave(false, cx),
            ViewAfter::Back => self.leave(true, cx),
            ViewAfter::None => {}
        }
        if let Some(open) = result.open {
            self.open_view(&open.path, &open.params, open.presentation, cx);
        }
    }

    /// Quitte ce volet après un geste abouti : ce qui est dessous se relit AUSSITÔT (la grille
    /// derrière une feuille montre la demande qu'on vient d'y faire).
    fn leave(&mut self, back: bool, cx: &mut Context<Self>) {
        if let Some(opener) = self.opener.as_ref().and_then(gpui::WeakEntity::upgrade) {
            opener.update(cx, |opener, cx| opener.refresh(cx));
        }
        match self.kind {
            PaneKind::Sheet => modal::close(cx),
            PaneKind::Stacked => {
                let _ = self.stack.update(cx, |stack, cx| stack.pop(cx));
            }
            // La page de l'entrée : « fermer » n'a rien à fermer, « revenir » rend la page d'avant.
            PaneKind::Page if back => {
                if !route::back(cx) {
                    route::replace("/", cx);
                }
            }
            PaneKind::Page | PaneKind::Slot => self.refresh(cx),
        }
    }

    /// Ce volet est-il dans une feuille (sa pile vit dans la modale) ?
    pub(crate) fn in_sheet(&self, cx: &Context<Self>) -> bool {
        self.stack.upgrade().is_some_and(|stack| stack.read(cx).is_sheet())
    }

    /// Le Retour d'une page empilée, la croix d'une feuille.
    pub(crate) fn close(&mut self, cx: &mut Context<Self>) {
        match self.kind {
            PaneKind::Sheet => modal::close(cx),
            PaneKind::Stacked => {
                let _ = self.stack.update(cx, |stack, cx| stack.pop(cx));
            }
            PaneKind::Page | PaneKind::Slot => {}
        }
    }
}
