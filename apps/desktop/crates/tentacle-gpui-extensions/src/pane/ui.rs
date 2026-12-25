//! L'état d'INTERFACE d'un volet — ce que l'utilisateur a fait de la vue et que l'extension ne
//! connaît pas : sections repliées, détails dépliés, mode sélection, pages suivantes déjà lues,
//! diapositive montrée, menu ouvert. Il SURVIT aux relectures (toutes les 4 à 60 s) : chaque clé
//! est bâtie de la place du nœud dans la vue et de l'identifiant de l'élément, jamais d'un rang.
use std::collections::{BTreeSet, HashMap, HashSet};

use gpui::{Entity, Subscription, Task};
use tentacle_client::{ViewFilterSection, ViewGridItem, ViewListItem, ViewMore};

use crate::fields::FieldSet;

/// Les pages suivantes d'une collection, lues par l'app après la première.
#[derive(Clone, Default)]
pub struct MoreState {
    pub list: Vec<ViewListItem>,
    pub grid: Vec<ViewGridItem>,
    /// La page suivante que la DERNIÈRE page lue annonce (`None` : la fin).
    pub next: Option<ViewMore>,
    /// Une page suivante a été lue : `next` fait foi, plus celui de la vue.
    pub advanced: bool,
    pub loading: bool,
    pub failed: bool,
}

/// Les filtres d'un nœud montrés en panneau (la feuille latérale les relit ici).
pub struct FilterPanel {
    pub sections: Vec<ViewFilterSection>,
    pub result_count: Option<u32>,
}

#[derive(Default)]
pub struct Ui {
    /// Les jeux de champs (formulaire, filtres, contrôles d'une ligne), par portée.
    pub fields: HashMap<String, (Entity<FieldSet>, Subscription)>,
    /// Les sections que l'utilisateur a repliées ou dépliées (clé du nœud → replié).
    pub collapsed: HashMap<String, bool>,
    /// Les lignes dont le détail est déplié (`<nœud>/<élément>`).
    pub expanded: HashSet<String>,
    /// Les textes dépliés (« Lire la suite »).
    pub unclamped: HashSet<String>,
    /// La collection en mode sélection (clé du nœud) et les éléments choisis.
    pub selecting: Option<String>,
    pub selected: BTreeSet<String>,
    /// La collection dont « Sélectionner » est monté au bout de la rangée d'outils (clé du nœud).
    pub lifted_select: Option<String>,
    /// Les pages suivantes, par collection.
    pub more: HashMap<String, MoreState>,
    /// La diapositive montrée, par carrousel.
    pub slide: HashMap<String, usize>,
    /// Le défilement de chaque rangée (clé du nœud) : ses flèches le lisent et le font glisser (L-12).
    pub tracks: HashMap<String, gpui::ScrollHandle>,
    /// La même piste, qui glisse pour montrer entière sa carte ouverte.
    pub follows: HashMap<String, tentacle_gpui_kit::rail::follow::Follower>,
    /// Le menu « ⋯ » ouvert (un seul à la fois).
    pub menu: Option<String>,
    /// La case survolée (son plateau se MONTE au survol, jamais masqué à l'opacité 0).
    pub hovered: Option<String>,
    /// La note visée au curseur, avant l'envoi (clé du nœud).
    pub rating: HashMap<String, f64>,
    /// Les panneaux de filtres de la vue, par nœud (posés au rendu).
    pub panels: HashMap<String, FilterPanel>,
    /// Les relectures de filtres en attente (anti-rebond), par nœud : en poser une annule la précédente.
    pub filter_timers: HashMap<String, Task<()>>,
    /// Le préchargement d'un onglet survolé, en attente (quitter l'onglet l'annule).
    pub warm_timer: Option<Task<()>>,
    /// La seconde qui passe est armée (les progressions avancent seules).
    pub ticking: bool,
    /// La dernière image a montré une progression qui avance seule.
    pub moving: bool,
    /// La largeur MESURÉE des grilles qui remplissent leur bloc (clé du nœud).
    pub widths: HashMap<String, f32>,
    /// La vue se montre en feuille PLEIN CADRE : son en-tête à fond d'image touche les bords de la
    /// feuille et porte la croix (posé à chaque rendu).
    pub hero: bool,
    /// Les couleurs de cette fiche, les dernières sues ; elle s'est ouverte avant sa vue (`pane/seeded.rs`), et depuis
    /// quand sa grande image couvre celle de la carte.
    pub hero_skin: Option<tentacle_gpui_kit::theme::Skin>,
    pub sown: bool,
    /// Ce que l'en-tête d'une fiche semée garde sous son titre, quoi qu'il arrive : le titre ne bouge plus.
    pub under_title: gpui::Pixels,
    pub covered: Option<std::time::Instant>,
    /// Ce que la carte savait, gardé une fois la vue là, et l'arrivée de cette vue (`pane/landing.rs`).
    pub card: Option<crate::seed::Seed>,
    pub landed: Option<super::landing::Landed>,
    /// La barre d'onglets ACCROCHÉE de la page (`tabs.sticky`) : sa clé et son nœud (posés au rendu),
    /// sa place dans le CONTENU défilé (mesurée à chaque peinture), et si la pile la redessine au
    /// bord haut de la fenêtre de défilement (décidé au rendu de la pile, au défilement de l'image).
    pub sticky: Option<(String, tentacle_client::ViewNode)>,
    pub sticky_offset: std::rc::Rc<std::cell::Cell<Option<f32>>>,
    pub sticky_pinned: bool,
    /// Le BAS de cette barre dans la fenêtre (accrochée ou non), relevé à la peinture : la
    /// bande-annonce d'une carte de la grille ne monte pas dessus.
    pub sticky_bottom: std::rc::Rc<std::cell::Cell<Option<f32>>>,
    /// Le jour d'aujourd'hui jusqu'où la page a déjà défilé (M-15) : une fois par jour, jamais à chaque relecture.
    pub today_seen: std::rc::Rc<std::cell::RefCell<Option<String>>>,
    /// La hauteur de la scène montrée à cette image ; 0 : la page n'en a pas.
    pub scene_height: gpui::Pixels,
    /// Le décor de la scène, gardé d'une image à l'autre (son fondu).
    pub decor: Option<Entity<crate::nodes::Decor>>,
    pub scene_strip: gpui::ScrollHandle,
    /// L'image que la page met en avant à cette image, et celle qui l'éclaire (`pane/film.rs`).
    pub film: Option<String>,
    pub lit: Option<String>,
    /// Une section loin de l'écran n'est qu'une cale à cette image ; l'image mise en avant vient d'après elle.
    pub skipped: bool,
    pub after_skip: bool,
    pub skins_missing: bool,
    pub skins_armed: bool,
    pub skins_tries: u8,
    /// Le jour déplié d'un mois (« AAAA-MM-JJ »).
    pub open_day: Option<String>,
    /// La période montrée par chaque calendrier, et le sens du dernier passage de l'une à l'autre.
    pub periods: HashMap<String, (String, f32)>,
    /// La couleur de chaque affiche qui arrive, et la hauteur d'où elle monte (`nodes/reveal.rs`).
    pub rises: HashMap<String, crate::nodes::Rise>,
    /// Les places relevées des lignes des longues listes (leur fenêtrage, `pane/rows.rs`).
    pub rows: super::rows::RowPlaces,
}

impl Ui {
    /// Un repli : celui de l'utilisateur, sinon celui que la vue déclare.
    pub fn is_collapsed(&self, key: &str, declared: bool) -> bool {
        self.collapsed.get(key).copied().unwrap_or(declared)
    }

    pub fn toggle_selected(&mut self, id: &str) {
        if !self.selected.remove(id) {
            self.selected.insert(id.to_owned());
        }
    }

    pub fn leave_selection(&mut self) {
        self.selecting = None;
        self.selected.clear();
    }
}
