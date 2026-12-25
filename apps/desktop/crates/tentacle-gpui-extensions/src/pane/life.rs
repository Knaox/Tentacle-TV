//! La VIE d'un volet : ouvrir et surveiller, changer d'état, relire, réessayer, lâcher.
use std::collections::BTreeMap;
use std::rc::Rc;
use std::time::Duration;

use gpui::{App, Context};
use tentacle_client::{Refused, ViewDocument, WatchedView};
use tentacle_gpui_kit::components::toast;
use tentacle_gpui_kit::engine;

use super::{Pane, PaneKind};
use crate::ask::{self, ViewAddress};
use crate::{cache, trace};

/// Avant ce délai, une vue qui n'est pas encore là ne montre RIEN (pas de squelette d'une image).
pub(super) const SKELETON_AFTER: Duration = Duration::from_millis(150);

impl Pane {
    /// Ouvre la vue et la surveille (une surveillance d'avant est lâchée ; une lecture d'avant s'arrête).
    pub(super) fn watch(&mut self, cx: &mut Context<Self>) {
        self.failed = None;
        self.watch_serial += 1;
        let serial = self.watch_serial;
        let client = engine::client(cx);
        if let Some(previous) = self.handle.take() {
            let client = client.clone();
            cx.spawn(async move |_, _| ask::unwatch(&client, previous).await)
                .detach();
        }
        let address = self.address.clone();
        self.watching = Some(cx.spawn(async move |pane, cx| {
            let answer = ask::watch(&client, address.clone()).await;
            let handle = answer.as_ref().ok().map(|watched| watched.handle);
            // Le volet est parti, ou une autre surveillance l'a remplacée : celle-ci se lâche.
            let kept = pane
                .update(cx, |pane, cx| pane.watched(serial, &address, answer, cx))
                .unwrap_or(false);
            if let (false, Some(handle)) = (kept, handle) {
                ask::unwatch(&client, handle).await;
            }
        }));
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
            Err(refused) => self.lost(&refused.code, cx),
        }
        cx.notify();
        true
    }

    /// Le squelette ne paraît qu'après `SKELETON_AFTER` : une vue qui arrive avant ne clignote pas.
    pub(super) fn arm_skeleton(&mut self, cx: &mut Context<Self>) {
        if self.doc.is_some() || self.seed.is_some() {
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

    /// Le volet tombe : le moteur cesse de relire sa vue.
    pub(super) fn released(&mut self, cx: &mut App) {
        let Some(handle) = self.handle.take() else { return };
        if !engine::is_installed(cx) {
            return;
        }
        let client = engine::client(cx);
        cx.spawn(async move |_| ask::unwatch(&client, handle).await).detach();
    }

    /// Pose une vue lue : elle est gardée pour la prochaine fois, et l'état d'interface qui n'a
    /// plus d'objet (sélection, pages suivantes d'un autre état) est oublié.
    pub(crate) fn set_doc(&mut self, doc: Rc<ViewDocument>, asked: &ViewAddress, cx: &mut Context<Self>) {
        // Relue sans rien de neuf : la vue montrée reste la même, rien ne se refait.
        let doc = match &self.doc {
            Some(shown) if **shown == *doc => shown.clone(),
            _ => doc,
        };
        cache::write(cx, asked, &doc);
        let state_changed = self.doc.as_ref().is_some_and(|previous| previous.state != doc.state);
        if state_changed {
            self.ui.more.clear();
            self.ui.lit = None;
            self.ui.leave_selection();
        }
        self.doc = Some(doc);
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
        let cached = cache::read(cx, &target);
        trace::mark(
            "restate",
            &self.address.path,
            if cached.is_some() { "cache" } else { "attente" },
        );
        if let Some(doc) = cached {
            self.doc = Some(doc);
            self.ui.more.clear();
            self.ui.lit = None;
        }
        self.ui.leave_selection();
        self.keep_state(&state, cx);
        self.wanted = Some(state.clone());
        cx.notify();
        self.send_restate(state, cx);
    }

    /// Il part tout de suite, sans attendre le précédent : celui-là, dépassé, s'arrête.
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
        self.turning = Some(cx.spawn(async move |pane, cx| {
            let answer = ask::restate(&client, handle, state, BTreeMap::new()).await;
            let _ = pane.update(cx, |pane, cx| pane.restated(&asked, answer, cx));
        }));
    }

    fn restated(&mut self, asked: &ViewAddress, answer: Result<ViewDocument, Refused>, cx: &mut Context<Self>) {
        self.restating = false;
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
    pub(super) fn reload(&mut self, fresh: bool, cx: &mut Context<Self>) {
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
