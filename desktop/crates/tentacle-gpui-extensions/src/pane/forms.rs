//! Le lien entre un volet et ses JEUX DE CHAMPS : qui les crée, ce que devient une saisie.
//!
//! - un FORMULAIRE garde ses saisies jusqu'à l'envoi (Entrée ou son bouton) ;
//! - des FILTRES `live` relisent la vue à chaque changement (un champ de texte attend son
//!   `debounceMs`), sinon un bouton applique ;
//! - le CONTRÔLE d'une ligne ou d'une cellule enregistre aussitôt (`change`), sa valeur montrée
//!   sans attendre ; un refus la rend.
use std::collections::BTreeMap;
use std::time::Duration;

use gpui::{AppContext, Context, Entity};
use tentacle_client::{ViewAction, ViewField, ViewFieldKind, ViewValue, state_text};

use super::Pane;
use crate::fields::{FieldEvent, FieldLayout, FieldSet};

/// Un curseur de filtre qu'on fait glisser ne relit pas la vue à chaque cran.
const SLIDE_DEBOUNCE: Duration = Duration::from_millis(180);

/// Ce que le volet fait d'un évènement d'un jeu de champs.
#[derive(Clone)]
pub enum FieldSink {
    /// Un formulaire : Entrée l'envoie.
    Form { submit: ViewAction },
    /// Des filtres : `key` : le nœud ; `live` : chaque changement relit.
    Filters { key: String, live: bool },
    /// Un contrôle : son geste d'enregistrement.
    Control { change: ViewAction },
    /// Rien (les champs d'une feuille de confirmation sont lus à l'envoi).
    None,
}

impl Pane {
    /// Le jeu de champs de cette portée (créé à la première image, gardé ensuite : le focus et la
    /// saisie survivent aux relectures) ; ses définitions suivent la vue.
    pub(crate) fn field_set(
        &mut self,
        scope: &str,
        fields: &[ViewField],
        layout: FieldLayout,
        sink: FieldSink,
        cx: &mut Context<Self>,
    ) -> Entity<FieldSet> {
        if let Some((set, _)) = self.ui.fields.get(scope) {
            let set = set.clone();
            if set.read(cx).fields != fields {
                let fields = fields.to_vec();
                set.update(cx, |set, cx| set.set_fields(fields, cx));
            }
            return set;
        }
        let set = cx.new(|_| FieldSet::new(scope, fields.to_vec(), layout));
        let owner = scope.to_owned();
        let subscription = cx.subscribe(&set, move |pane: &mut Pane, set, event: &FieldEvent, cx| {
            pane.on_field_event(&owner, &sink, &set, event, cx);
        });
        self.ui.fields.insert(scope.to_owned(), (set.clone(), subscription));
        set
    }

    fn on_field_event(
        &mut self,
        scope: &str,
        sink: &FieldSink,
        set: &Entity<FieldSet>,
        event: &FieldEvent,
        cx: &mut Context<Self>,
    ) {
        match (sink, event) {
            (FieldSink::Form { submit }, FieldEvent::Submit) => self.submit_form(scope, submit, cx),
            (FieldSink::Filters { key, .. }, FieldEvent::Submit) => self.apply_filters(key, cx),
            (FieldSink::Filters { key, live: true }, FieldEvent::Changed(field)) => {
                let delay = set
                    .read(cx)
                    .fields
                    .iter()
                    .find(|known| &known.key == field)
                    .map(|known| match known.kind {
                        ViewFieldKind::Search | ViewFieldKind::Text => {
                            Duration::from_millis(u64::from(known.debounce_ms.unwrap_or(250)))
                        }
                        ViewFieldKind::Slider | ViewFieldKind::Range | ViewFieldKind::Number => SLIDE_DEBOUNCE,
                        _ => Duration::ZERO,
                    });
                self.schedule_filters(key, delay.unwrap_or(Duration::ZERO), cx);
            }
            // Des filtres à appliquer : le pied (« Voir N résultats ») se redessine.
            (FieldSink::Filters { live: false, .. }, FieldEvent::Changed(_)) => cx.notify(),
            (FieldSink::Control { change }, FieldEvent::Changed(field)) => {
                let value = set.read(cx).value(field);
                let values = BTreeMap::from([(field.clone(), value)]);
                self.act(change, scope, values, None, cx);
            }
            _ => {}
        }
    }

    /// Envoie un formulaire : ses champs obligatoires d'abord, puis son geste avec les valeurs.
    pub(crate) fn submit_form(&mut self, scope: &str, action: &ViewAction, cx: &mut Context<Self>) {
        let Some(set) = self.ui.fields.get(scope).map(|(set, _)| set.clone()) else {
            return;
        };
        if set.read(cx).missing_required() {
            set.update(cx, |set, cx| {
                set.flagged = true;
                cx.notify();
            });
            return;
        }
        let values = set.read(cx).values();
        self.act(action, scope, values, None, cx);
    }

    /// Les jeux de champs des sections d'un nœud de filtres.
    fn filter_sets(&self, key: &str) -> Vec<Entity<FieldSet>> {
        let prefix = format!("filters:{key}:");
        self.ui
            .fields
            .iter()
            .filter(|(scope, _)| scope.starts_with(&prefix))
            .map(|(_, (set, _))| set.clone())
            .collect()
    }

    /// Des filtres ont-ils des saisies qui attendent « Appliquer » ?
    pub(crate) fn filters_pending(&self, key: &str, cx: &Context<Self>) -> bool {
        self.filter_sets(key).iter().any(|set| set.read(cx).has_edits())
    }

    fn schedule_filters(&mut self, key: &str, delay: Duration, cx: &mut Context<Self>) {
        if delay.is_zero() {
            self.ui.filter_timers.remove(key);
            self.apply_filters(key, cx);
            return;
        }
        let owner = key.to_owned();
        // Remplacer la tâche annule la précédente : seule la dernière frappe relit.
        let task = cx.spawn(async move |pane, cx| {
            cx.background_executor().timer(delay).await;
            let _ = pane.update(cx, |pane, cx| {
                pane.ui.filter_timers.remove(&owner);
                pane.apply_filters(&owner, cx);
            });
        });
        self.ui.filter_timers.insert(key.to_owned(), task);
    }

    /// Applique les filtres : chaque saisie devient une clé de l'état, la vue se relit.
    pub(crate) fn apply_filters(&mut self, key: &str, cx: &mut Context<Self>) {
        let mut set_state = BTreeMap::new();
        for set in self.filter_sets(key) {
            for (field, value) in set.read(cx).edited() {
                set_state.insert(field.clone(), state_text(value));
            }
        }
        if !set_state.is_empty() {
            self.restate(set_state, cx);
        }
    }

    /// « Effacer » : chaque filtre posé revient à vide.
    pub(crate) fn clear_filters(&mut self, key: &str, cx: &mut Context<Self>) {
        let mut set_state = BTreeMap::new();
        for set in self.filter_sets(key) {
            let keys: Vec<String> = set.read(cx).fields.iter().map(|field| field.key.clone()).collect();
            set.update(cx, |set, cx| set.clear_edits(cx));
            for field in keys {
                set_state.insert(field, String::new());
            }
        }
        self.restate(set_state, cx);
    }

    /// Un geste a fini : la portée de sa clé (`<portée>/<geste>`) rend ses saisies — abouti, les
    /// champs reprennent la vue relue ; refusé, un contrôle reprend la valeur d'avant.
    pub(crate) fn settle_fields(&mut self, run_key: &str, cx: &mut Context<Self>) {
        let Some((scope, _)) = run_key.rsplit_once('/') else {
            return;
        };
        if let Some((set, _)) = self.ui.fields.get(scope) {
            set.clone().update(cx, |set, cx| set.clear_edits(cx));
        }
    }

    /// La valeur montrée d'un contrôle (la saisie en attente de l'écho du serveur, sinon la vue).
    pub(crate) fn control_value(&self, scope: &str, field: &ViewField, cx: &Context<Self>) -> ViewValue {
        self.ui
            .fields
            .get(scope)
            .map_or_else(|| field.value.clone(), |(set, _)| set.read(cx).value(&field.key))
    }
}
