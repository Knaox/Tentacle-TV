//! Le MENU DE DÉBOGAGE (`apps/web/src/dev/` de la référence : bouton DEBUG, F9, onglets « Actions »
//! et « Diagnostic ») — ce qu'une ZONE y ajoute sans connaître la coquille : ses ACTIONS (une
//! bascule, un geste, des choix), ses SECTIONS du diagnostic (des lignes clé → valeur, bonne ou
//! mauvaise) et le BADGE posé sur la vidéo. La coquille tient le bouton, le panneau, ses sections à
//! elle (application, système, mémoire, navigation, réseau, images) et le compteur d'images.
//!
//! Ce qui n'existe pas sur ce système ne s'affiche pas : une action dit ses BESOINS (`needs`), une
//! section se compose d'après le contexte (`debug::context`) — la règle est dans `platform.rs`.
//!
//! ```ignore
//! // Dans `init` du lecteur :
//! debug::add_action(cx, DebugAction::switch("passthrough", DebugGroup::Display, "Passthrough HDR", "p")
//!     .needs(&[Need::Playback])
//!     .status(|cx| DebugStatus::on(player::passthrough(cx)))
//!     .run(|_, window, cx| player::toggle_passthrough(window, cx)));
//! debug::add_sections(cx, |cx| player::debug_sections(&debug::context(cx), cx));
//! ```
//! Inerte hors d'un lancement de débogage (`apps/desktop/run.sh`) : rien n'est rendu, rien n'est relu.
mod platform;
mod registry;

use std::rc::Rc;

use gpui::{App, Window};

pub use platform::{DebugContext, Need, Os, PlatformTraits, ScreenHdr, UiCapture};
pub use registry::{
    actions, add_action, add_sections, context, offer, platform_traits, screen_hdr, sections, set_badge,
    set_playback_probe, set_screen_hdr, shown_badge, update_platform, visible, waiting_for_playback,
};

/// Le menu est-il demandé pour ce lancement ? (`apps/desktop/run.sh` le demande ; jamais un paquet livré.)
pub fn wanted() -> bool {
    std::env::var("TENTACLE_DEBUG_MENU").is_ok_and(|value| value == "1" || value == "on")
}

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

/// L'état d'une action, relu à chaque ouverture : allumée, sa valeur en cours. Une action qui ne
/// peut pas agir ici n'est pas montrée (`needs`) ; `unavailable` reste pour un empêchement
/// PASSAGER, dit en mots à la place de la phrase d'aide (jamais une ligne grisée sans sa raison).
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
    /// Ce dont elle a besoin pour EXISTER ici (`platform.rs`) : un besoin manquant, elle n'est pas montrée.
    pub needs: &'static [Need],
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
            needs: &[],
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

    /// Les besoins de l'action : hors d'eux, elle ne s'affiche pas.
    pub fn needs(mut self, needs: &'static [Need]) -> Self {
        self.needs = needs;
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

    /// Une ligne qui n'existe que si `shown` (un besoin de la plateforme : `ctx.has(Need::…)`).
    pub fn line_if(self, shown: bool, key: &str, value: impl Into<String>, state: Option<bool>) -> Self {
        if shown { self.line(key, value, state) } else { self }
    }

    /// Le VERDICT : en tête du diagnostic, sur toute la largeur.
    pub fn verdict(mut self) -> Self {
        self.emphasis = true;
        self
    }
}

/// Le ton du badge posé sur la vidéo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BadgeTone {
    /// Le HDR arrive à l'écran.
    Good,
    /// Rien à signaler (contenu SDR).
    Plain,
    /// À voir : un contenu HDR ramené en SDR.
    Warn,
    /// On ne sait pas (la sortie ne se dit pas).
    Unknown,
}

/// Le BADGE du débogage, dans un coin de la vidéo pendant une lecture : « HDR », « SDR »…
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebugBadge {
    pub label: String,
    pub tone: BadgeTone,
    /// La phrase de l'infobulle (source → sortie).
    pub detail: String,
}
