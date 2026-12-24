//! La VIE d'un volet : ouvrir et surveiller, changer d'état, relire, réessayer, lâcher.
use std::collections::BTreeMap;
use std::rc::Rc;
use std::time::Duration;

use gpui::{App, Context};
use tentacle_client::{Refused, VIEW_EVICTED, VIEW_NOT_WATCHED, ViewDocument, WatchedView};
use tentacle_gpui_kit::components::toast;
use tentacle_gpui_kit::{engine, route};

use super::{Pane, PaneKind};
use crate::ask::{self, ViewAddress};
use crate::{cache, trace};

/// Avant ce délai, une vue qui n'est pas encore là ne montre RIEN (pas de squelette d'une image).
pub(super) const SKELETON_AFTER: Duration = Duration::from_millis(150);
/// Une vue perdue (`viewLost`) se redemande après ce délai.
const LOST_RETRY: Duration = Duration::from_secs(5);

impl Pane {
    /// Ouvre la vue et la surveille (une surveillance d'avant est lâchée).
    pub(super) fn watch(&mut self, cx: &mut Context<Self>) {
        self.failed = None;
        self.watch_serial += 1;
        let serial = self.watch_serial;
        let previous = self.handle.take();
        let client = engine::client(cx);
        let address = self.address.clone();
        cx.spawn(async move |pane, cx| {
            if let Some(previous) = previous {
                ask::unwatch(&client, previous).await;
            }
            let answer = ask::watch(&client, address.clone()).await;
            let handle = answer.as_ref().ok().map(|watched| watched.handle);
            // Le volet est parti, ou une autre surveillance l'a remplacée : celle-ci se lâche.
            let kept = pane
                .update(cx, |pane, cx| pane.watched(serial, &address, answer, cx))
                .unwrap_or(false);
            if let (false, Some(handle)) = (kept, handle) {
                ask::unwatch(&client, handle).await;
            }
        })
        .detach();
    }

    fn watched(
        &mut self,
        serial: u64,
        asked: &ViewAddress,
        answer: Result<WatchedView, Refused>,
        cx: &mut Context<Self>,
    ) -> bool {
        if serial != self.watch_serial {
            return false;
        }
        match answer {
            Ok(watched) => {
                trace::mark("watched", &self.address.path, "");
                self.handle = Some(watched.handle);
                self.stale = false;
                self.wanted = None;
                self.touched.clear();
                // À l'ARRIVÉE de la page seulement (jamais une relecture, un changement d'état ni
                // une vue du cache) : la vue que le document demande d'ouvrir par-dessus elle.
                let arrival = (!std::mem::replace(&mut self.arrived, true) && self.kind == PaneKind::Page)
                    .then(|| watched.view.open.clone())
                    .flatten();
                self.set_doc(Rc::new(*watched.view), asked, cx);
                if let Some(open) = arrival {
                    self.open_view(&open.path, &open.params, open.presentation, cx);
                    self.forget_arrival_keys(cx);
                }
            }
            // Une vue du cache reste affichée : seul un volet VIDE dit le refus.
            Err(refused) if self.doc.is_none() => self.failed = Some(refused.code),
            Err(_) => self.stale = true,
        }
        cx.notify();
        true
    }

    /// Le squelette ne paraît qu'après `SKELETON_AFTER` : une vue qui arrive avant ne clignote pas.
    pub(super) fn arm_skeleton(&mut self, cx: &mut Context<Self>) {
        if self.doc.is_some() {
            return;
        }
        cx.spawn(async move |pane, cx| {
            cx.background_executor().timer(SKELETON_AFTER).await;
            let _ = pane.update(cx, |_, cx| cx.notify());
        })
        .detach();
    }

    /// « Réessayer » d'un volet refusé : une surveillance neuve.
    pub(crate) fn retry(&mut self, cx: &mut Context<Self>) {
        self.born = std::time::Instant::now();
        self.watch(cx);
        self.arm_skeleton(cx);
        cx.notify();
    }

    /// Le volet est-il le DESSUS de sa pile (celui qu'on voit) ?
    pub(crate) fn is_top(&self, cx: &Context<Self>) -> bool {
        let me = cx.entity_id();
        self.stack
            .upgrade()
            .is_some_and(|stack| stack.read(cx).top_id() == Some(me))
    }

    /// Redevenu le dessus de sa pile : un volet dont la surveillance s'est perdue pendant qu'il était caché s'y
    /// ré-abonne.
    pub(crate) fn resume_if_orphan(&mut self, cx: &mut Context<Self>) {
        if self.handle.is_none() && self.stale && self.doc.is_some() {
            self.watch(cx);
        }
    }

    /// Le volet tombe : le moteur cesse de relire sa vue.
    pub(super) fn released(&mut self, cx: &mut App) {
        let Some(handle) = self.handle.take() else { return };
        if !engine::is_installed(cx) {
            return;
        }
        let client = engine::client(cx);
        cx.spawn(async move |_| ask::unwatch(&client, handle).await).detach();
    }

    /// Les clés d'ARRIVÉE (`arrival`) consommées par le `open` du document : l'adresse les perd, sans
    /// entrée d'historique de plus (le `replaceState` de la référence) — un second lien vers le même
    /// titre rouvre sa feuille (une adresse identique ne navigue pas), Retour ne la rejoue pas. La
    /// page sans ces clés est gardée d'avance : elle renaît dans l'image.
    fn forget_arrival_keys(&self, cx: &mut Context<Self>) {
        let Some(doc) = self.doc.clone() else { return };
        let consumed = |key: &str, value: &str| super::arrival::consumed(&self.address.state, &doc.state, key, value);
        let mut current = route::current(cx);
        let before = current.query.len();
        current.query.retain(|(key, value)| !consumed(key, value));
        if current.query.len() == before {
            return;
        }
        let mut kept = self.address.clone();
        kept.state.retain(|key, value| !consumed(key, value));
        cache::write(cx, &kept, &doc);
        cx.defer(move |cx| route::replace_without_exit(current, cx));
    }

    /// Pose une vue lue : elle est gardée pour la prochaine fois, et l'état d'interface qui n'a
    /// plus d'objet (sélection, pages suivantes d'un autre état) est oublié.
    pub(crate) fn set_doc(&mut self, doc: Rc<ViewDocument>, asked: &ViewAddress, cx: &mut Context<Self>) {
        cache::write(cx, asked, &doc);
        let state_changed = self.doc.as_ref().is_some_and(|previous| previous.state != doc.state);
        if state_changed {
            self.ui.more.clear();
            self.ui.leave_selection();
        }
        self.doc = Some(doc);
    }

    /// La vue ne se relit plus : la dernière reste, on redemande après un délai (le moteur ne
    /// reprogramme rien après un refus).
    pub(super) fn lost(&mut self, code: &str, cx: &mut Context<Self>) {
        // La surveillance n'est plus (lâchée à la borne du moteur, ou disparue) : le volet n'a plus de numéro, et
        // la redemande plus bas le ré-abonne (`reload` sans numéro = `watch`) — s'il est le dessus de sa pile ; un
        // volet caché le fera quand la pile le redécouvre (`resume_if_orphan`).
        if code == VIEW_EVICTED || code == VIEW_NOT_WATCHED {
            self.handle = None;
        }
        if self.doc.is_none() {
            self.failed = Some(code.to_owned());
            cx.notify();
            return;
        }
        self.stale = true;
        cx.notify();
        let serial = self.watch_serial;
        cx.spawn(async move |pane, cx| {
            cx.background_executor().timer(LOST_RETRY).await;
            let _ = pane.update(cx, |pane, cx| {
                if pane.stale && serial == pane.watch_serial && (pane.handle.is_some() || pane.is_top(cx)) {
                    pane.reload(false, cx);
                }
            });
        })
        .detach();
    }

    /// Change des clés de l'état (onglet, filtre, période) : montré aussitôt, relu par le moteur.
    pub(crate) fn restate(&mut self, set: BTreeMap<String, String>, cx: &mut Context<Self>) {
        let mut state = self.state();
        for (scope, (fields, _)) in &self.ui.fields {
            if scope.starts_with("filters:") {
                fields.update(cx, |fields, cx| fields.settle_state(&set, cx));
            }
        }
        for key in set.keys() {
            if !self.touched.contains(key) {
                self.touched.push(key.clone());
            }
        }
        state.extend(set);
        if self.wanted.is_none() && self.doc.as_ref().is_some_and(|doc| doc.state == state) {
            self.touched.clear();
            return;
        }
        let target = ViewAddress {
            state: state.clone(),
            ..self.address.clone()
        };
        // Un état déjà vu : sa vue dans l'image du clic, la réponse la remplacera.
        let cached = cache::read(cx, &cache::key(&target));
        trace::mark(
            "restate",
            &self.address.path,
            if cached.is_some() { "cache" } else { "attente" },
        );
        if let Some((doc, _)) = cached {
            self.doc = Some(doc);
            self.ui.more.clear();
        }
        self.ui.leave_selection();
        self.wanted = Some(state.clone());
        cx.notify();
        if self.restating {
            // Un seul changement en vol : le dernier demandé part quand celui-ci revient.
            self.queued = Some(state);
        } else {
            self.send_restate(state, cx);
        }
    }

    fn send_restate(&mut self, state: BTreeMap<String, String>, cx: &mut Context<Self>) {
        let asked = ViewAddress {
            state: state.clone(),
            ..self.address.clone()
        };
        let Some(handle) = self.handle else {
            // Pas encore surveillée : la surveillance repart de cet état.
            self.address = asked;
            self.watch(cx);
            return;
        };
        self.restating = true;
        let client = engine::client(cx);
        cx.spawn(async move |pane, cx| {
            let answer = ask::restate(&client, handle, state, BTreeMap::new()).await;
            let _ = pane.update(cx, |pane, cx| pane.restated(&asked, answer, cx));
        })
        .detach();
    }

    fn restated(&mut self, asked: &ViewAddress, answer: Result<ViewDocument, Refused>, cx: &mut Context<Self>) {
        self.restating = false;
        if let Some(next) = self.queued.take() {
            // Dépassée par un changement plus récent : gardée pour plus tard, jamais montrée.
            if let Ok(doc) = answer {
                cache::write(cx, asked, &Rc::new(doc));
            }
            self.send_restate(next, cx);
            return;
        }
        self.wanted = None;
        self.touched.clear();
        trace::mark(
            "restated",
            &self.address.path,
            if answer.is_ok() { "vue" } else { "refus" },
        );
        match answer {
            Ok(doc) => {
                self.stale = false;
                self.set_doc(Rc::new(doc), asked, cx);
            }
            Err(refused) => toast::failed(cx, ask::refusal_text(&refused.code)),
        }
        cx.notify();
    }

    /// Relit la vue APRÈS UN GESTE de l'utilisateur (« Actualiser », un `call` abouti, un geste de
    /// titre) : l'extension est priée de ne pas servir une copie gardée (`fresh`).
    pub(crate) fn refresh(&mut self, cx: &mut Context<Self>) {
        self.reload(true, cx);
    }

    /// Relit la vue maintenant ; ce qui a changé arrive en évènement.
    fn reload(&mut self, fresh: bool, cx: &mut Context<Self>) {
        let Some(handle) = self.handle else {
            self.watch(cx);
            return;
        };
        self.refreshing += 1;
        self.stale = false;
        cx.notify();
        let client = engine::client(cx);
        cx.spawn(async move |pane, cx| {
            ask::refresh(&client, handle, fresh).await;
            let _ = pane.update(cx, |pane, cx| {
                pane.refreshing = pane.refreshing.saturating_sub(1);
                cx.notify();
            });
        })
        .detach();
    }
}
