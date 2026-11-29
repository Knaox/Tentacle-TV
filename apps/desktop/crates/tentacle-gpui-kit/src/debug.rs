//! Le MENU DE DÉBOGAGE (`apps/web/src/dev/` de la référence : bouton DEBUG, F9, onglets « Actions »
//! et « Diagnostic ») — ce qu'une ZONE y ajoute sans connaître la coquille : ses ACTIONS (une
//! bascule, un geste, des choix) et ses SECTIONS du diagnostic (des lignes clé → valeur, bonne ou
//! mauvaise). La coquille tient le bouton, le panneau, ses sections à elle (application,
//! navigation, réseau, images, mémoire) et le compteur d'images.
//!
//! ```ignore
//! // Dans `init` du lecteur :
//! debug::add_action(cx, DebugAction::switch("hwdec", DebugGroup::Player, "Décodage matériel", "h")
//!     .hint("mpv : hwdec")
//!     .status(|cx| DebugStatus::on(player::hwdec_on(cx)))
//!     .run(|_, window, cx| player::toggle_hwdec(window, cx)));
//! debug::add_section(cx, |cx| player::debug_sections(cx));
//! ```
//! Inerte hors d'un lancement de débogage (`apps/desktop/run.sh`) : rien n'est rendu, rien n'est relu.
use std::rc::Rc;

use gpui::{App, Global, Window};

/// Les groupes de l'onglet « Actions », dans l'ordre (`DEBUG_GROUPS` de la référence).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DebugGroup {
    App,
    Display,
    Player,
    Failures,
}

impl DebugGroup {
    pub const ORDER: [DebugGroup; 4] = [Self::App, Self::Display, Self::Player, Self::Failures];

    pub fn label(self) -> &'static str {
        match self {
            Self::App => "Application",
            Self::Display => "Affichage",
            Self::Player => "Lecteur",
            Self::Failures => "Pannes simulées",
        }
    }
}

/// L'état d'une action, relu à chaque ouverture : allumée, sa valeur en cours, ou POURQUOI elle ne
/// peut pas agir ici (la raison prend la place de la phrase d'aide).
#[derive(Clone, Debug, Default)]
pub struct DebugStatus {
    pub on: Option<bool>,
    pub value: Option<String>,
    pub unavailable: Option<String>,
}

impl DebugStatus {
    pub fn on(on: bool) -> Self {
        Self {
            on: Some(on),
            ..Self::default()
        }
    }

    pub fn value(value: impl Into<String>) -> Self {
        Self {
            value: Some(value.into()),
            ..Self::default()
        }
    }

    pub fn unavailable(why: impl Into<String>) -> Self {
        Self {
            unavailable: Some(why.into()),
            ..Self::default()
        }
    }
}

type Status = Rc<dyn Fn(&App) -> DebugStatus>;
/// Le geste : le choix retenu (`None` hors d'une action à choix), la fenêtre ; rend la phrase du pied.
type Run = Rc<dyn Fn(Option<&str>, &mut Window, &mut App) -> String>;

/// Une action du menu : un geste, une BASCULE (un interrupteur dit son état), ou des CHOIX.
#[derive(Clone)]
pub struct DebugAction {
    pub id: &'static str,
    pub group: DebugGroup,
    pub label: String,
    pub hint: String,
    /// La lettre qui la lance, panneau ouvert.
    pub key: &'static str,
    pub switch: bool,
    /// `(id, libellé)` des choix proposés sous la ligne.
    pub choices: Vec<(&'static str, String)>,
    pub status: Status,
    pub run: Run,
}

impl DebugAction {
    fn new(id: &'static str, group: DebugGroup, label: &str, key: &'static str, switch: bool) -> Self {
        Self {
            id,
            group,
            label: label.to_owned(),
            hint: String::new(),
            key,
            switch,
            choices: Vec::new(),
            status: Rc::new(|_| DebugStatus::default()),
            run: Rc::new(|_, _, _| String::new()),
        }
    }

    /// Un geste (« Vider le journal réseau »).
    pub fn button(id: &'static str, group: DebugGroup, label: &str, key: &'static str) -> Self {
        Self::new(id, group, label, key, false)
    }

    /// Une bascule (« Liquid Glass »), dont l'état se lit par `status`.
    pub fn switch(id: &'static str, group: DebugGroup, label: &str, key: &'static str) -> Self {
        Self::new(id, group, label, key, true)
    }

    pub fn hint(mut self, hint: &str) -> Self {
        hint.clone_into(&mut self.hint);
        self
    }

    pub fn choices(mut self, choices: &[(&'static str, &str)]) -> Self {
        self.choices = choices.iter().map(|(id, label)| (*id, (*label).to_owned())).collect();
        self
    }

    pub fn status(mut self, status: impl Fn(&App) -> DebugStatus + 'static) -> Self {
        self.status = Rc::new(status);
        self
    }

    pub fn run(mut self, run: impl Fn(Option<&str>, &mut Window, &mut App) -> String + 'static) -> Self {
        self.run = Rc::new(run);
        self
    }
}

/// Une ligne du diagnostic : `(clé, valeur, bonne / mauvaise / neutre)`.
pub type DebugLine = (String, String, Option<bool>);

/// Une section du diagnostic ; `emphasis` : le VERDICT, en tête, sur toute la largeur.
#[derive(Clone, Debug, Default)]
pub struct DebugSection {
    pub title: String,
    pub lines: Vec<DebugLine>,
    pub emphasis: bool,
}

impl DebugSection {
    pub fn new(title: &str) -> Self {
        Self {
            title: title.to_owned(),
            ..Self::default()
        }
    }

    pub fn line(mut self, key: &str, value: impl Into<String>, state: Option<bool>) -> Self {
        self.lines.push((key.to_owned(), value.into(), state));
        self
    }
}

type Sections = Rc<dyn Fn(&App) -> Vec<DebugSection>>;

#[derive(Default)]
struct DebugRegistry {
    actions: Vec<DebugAction>,
    sections: Vec<Sections>,
}

impl Global for DebugRegistry {}

/// Ajoute une action (la dernière d'un même identifiant l'emporte).
pub fn add_action(cx: &mut App, action: DebugAction) {
    let registry = cx.default_global::<DebugRegistry>();
    registry.actions.retain(|known| known.id != action.id);
    registry.actions.push(action);
}

/// Réserve une place de la référence : posée seulement si aucune zone n'a déjà pris cet
/// identifiant (celle qui viendra après la remplace par `add_action`).
pub fn offer(cx: &mut App, action: DebugAction) {
    let registry = cx.default_global::<DebugRegistry>();
    if !registry.actions.iter().any(|known| known.id == action.id) {
        registry.actions.push(action);
    }
}

/// Ajoute des sections au diagnostic (relues à chaque rafraîchissement du panneau).
pub fn add_sections(cx: &mut App, sections: impl Fn(&App) -> Vec<DebugSection> + 'static) {
    cx.default_global::<DebugRegistry>().sections.push(Rc::new(sections));
}

/// Les actions posées (la coquille).
pub fn actions(cx: &App) -> Vec<DebugAction> {
    cx.try_global::<DebugRegistry>()
        .map(|registry| registry.actions.clone())
        .unwrap_or_default()
}

/// Les sections des zones, dans l'ordre de leur pose (la coquille).
pub fn sections(cx: &App) -> Vec<DebugSection> {
    let builders: Vec<Sections> = cx
        .try_global::<DebugRegistry>()
        .map(|registry| registry.sections.clone())
        .unwrap_or_default();
    builders.iter().flat_map(|build| build(cx)).collect()
}
