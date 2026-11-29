//! Un JEU DE CHAMPS : les champs d'un formulaire, d'une section de filtres, d'une confirmation, le
//! contrôle d'une ligne ou d'une cellule. Une entité à part : taper ne redessine QUE le jeu, jamais
//! la vue entière. Il garde ce que l'utilisateur a changé (`edits`) par-dessus les valeurs que la
//! vue déclare, et le dit (`FieldEvent`) ; c'est le volet qui sait quoi en faire (envoyer, relire,
//! enregistrer aussitôt).
//!
//! Une relecture de la vue (toutes les 4 à 60 s) ne défait jamais une saisie : une valeur du
//! serveur ne remplace celle d'un champ que si l'utilisateur n'y a pas touché.
mod checklist;
mod choice;
mod render;
mod values;

use std::collections::{BTreeMap, HashMap};

use gpui::{Context, Entity, EventEmitter, Subscription};
use tentacle_client::{ViewField, ViewFieldKind, ViewValue};
use tentacle_gpui_kit::components::{InputState, TextAreaState};

pub use values::{is_posed, number_value, shown_number};

/// Comment le jeu se pose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldLayout {
    /// Un formulaire : le libellé au-dessus, le champ sur toute la largeur, l'aide dessous.
    Stacked,
    /// Des filtres en BARRE D'OUTILS : les champs côte à côte, compacts — un sélecteur dit son
    /// choix, le champ de recherche porte son libellé en texte d'attente.
    Toolbar,
    /// Un champ DANS une rangée d'outils, à côté d'un segmenté ou d'un bouton (« Mes demandes » :
    /// [recherche][Tout · Films · Séries]) : la recherche compacte, 40 de haut, 200 à 384 de large.
    Row,
    /// Une section du panneau des filtres : le champ sous le titre de sa section (un champ seul ne
    /// redit pas son libellé).
    Panel,
    /// Le contrôle d'une ligne ou d'une cellule : le champ seul, compact.
    Inline,
}

/// Ce que le jeu dit au volet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FieldEvent {
    /// La valeur de ce champ a changé.
    Changed(String),
    /// Entrée dans un champ de texte : envoyer.
    Submit,
}

pub struct FieldSet {
    pub(crate) scope: String,
    pub(crate) fields: Vec<ViewField>,
    pub(crate) layout: FieldLayout,
    /// Ce que l'utilisateur a changé (clé du champ → valeur).
    pub(crate) edits: BTreeMap<String, ViewValue>,
    inputs: HashMap<String, (Entity<InputState>, Subscription)>,
    areas: HashMap<String, (Entity<TextAreaState>, Subscription)>,
    /// Le dernier texte du SERVEUR posé dans chaque champ de saisie.
    synced: HashMap<String, String>,
    /// Un geste est en vol : les champs attendent.
    pub(crate) disabled: bool,
    /// Envoyé une fois sans un champ obligatoire : ils se signalent.
    pub(crate) flagged: bool,
}

impl EventEmitter<FieldEvent> for FieldSet {}

impl FieldSet {
    pub fn new(scope: impl Into<String>, fields: Vec<ViewField>, layout: FieldLayout) -> Self {
        Self {
            scope: scope.into(),
            fields,
            layout,
            edits: BTreeMap::new(),
            inputs: HashMap::new(),
            areas: HashMap::new(),
            synced: HashMap::new(),
            disabled: false,
            flagged: false,
        }
    }

    /// La vue a été relue : ses champs remplacent les définitions, les saisies restent.
    pub fn set_fields(&mut self, fields: Vec<ViewField>, cx: &mut Context<Self>) {
        if self.fields == fields {
            return;
        }
        // Une saisie qui vaut maintenant la valeur du serveur n'est plus une saisie.
        self.edits
            .retain(|key, edit| fields.iter().any(|field| &field.key == key && &field.value != edit));
        self.fields = fields;
        cx.notify();
    }

    /// La valeur d'un champ : la saisie, sinon celle que la vue déclare. Un SÉLECTEUR sans valeur
    /// vaut son premier choix prenable — ce qu'un sélecteur montre, et donc ce qui part.
    pub fn value(&self, key: &str) -> ViewValue {
        let field = self.fields.iter().find(|field| field.key == key);
        let value = self
            .edits
            .get(key)
            .or_else(|| field.map(|field| &field.value))
            .cloned()
            .unwrap_or(ViewValue::Null);
        match field {
            Some(field) if field.kind == ViewFieldKind::Select && values::is_empty(&value) => field
                .options
                .iter()
                .find(|option| !option.disabled)
                .map_or(value, |option| ViewValue::Text(option.value.clone())),
            _ => value,
        }
    }

    /// Les valeurs à ENVOYER : tous les champs ; un secret laissé vide n'est pas renvoyé.
    pub fn values(&self) -> BTreeMap<String, ViewValue> {
        self.fields
            .iter()
            .filter_map(|field| {
                let value = self.value(&field.key);
                let empty =
                    matches!(&value, ViewValue::Null) || matches!(&value, ViewValue::Text(text) if text.is_empty());
                (field.kind != ViewFieldKind::Secret || !empty).then(|| (field.key.clone(), value))
            })
            .collect()
    }

    /// Ce que l'utilisateur a changé, seulement.
    pub fn edited(&self) -> &BTreeMap<String, ViewValue> {
        &self.edits
    }

    pub fn has_edits(&self) -> bool {
        !self.edits.is_empty()
    }

    /// Un champ obligatoire est-il resté vide ? (Un secret déjà enregistré n'en est pas un.)
    pub fn missing_required(&self) -> bool {
        self.fields.iter().any(|field| {
            field.required
                && !(field.kind == ViewFieldKind::Secret && field.secret_set)
                && values::is_empty(&self.value(&field.key))
        })
    }

    /// Les saisies sont parties (geste abouti) : les champs reprennent les valeurs de la vue.
    pub fn clear_edits(&mut self, cx: &mut Context<Self>) {
        self.edits.clear();
        self.synced.clear();
        self.flagged = false;
        cx.notify();
    }

    /// Pose la valeur d'un champ et le dit.
    pub(crate) fn edit(&mut self, key: &str, value: ViewValue, cx: &mut Context<Self>) {
        let declared = self
            .fields
            .iter()
            .find(|field| field.key == key)
            .map(|field| &field.value);
        if declared == Some(&value) {
            self.edits.remove(key);
        } else {
            self.edits.insert(key.to_owned(), value);
        }
        cx.emit(FieldEvent::Changed(key.to_owned()));
        cx.notify();
    }
}
