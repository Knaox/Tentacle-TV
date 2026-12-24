//! CE QU'UNE ZONE MET DANS LA COLONNE. La coquille tient la colonne (la marque, la bascule, la recherche,
//! le pied) ; la LISTE du milieu est la sienne d'office — accueil, listes, bibliothèques, extensions —,
//! et celle d'une zone tant qu'on est chez elle (Octave : ses vues, ses playlists).
//!
//! ```ignore
//! // Dès que la liste change (une playlist créée, renommée…) :
//! column::set_sections(cx, "/octave", vec![
//!     ColumnSection::new(vec![ColumnEntry::new("octave-home", t!("music:home"), Icon::House, "/octave").filled(Icon::HouseFill)]),
//!     ColumnSection::titled(t!("music:playlists"), playlists),
//! ]);
//! ```
//! ⚠️ Sous le préfixe d'une zone qui n'a RIEN posé, la colonne ne paraît pas : la zone garde sa barre.
use std::rc::Rc;

use gpui::{App, Global, SharedString, Window};

use crate::Icon;

/// Une ligne de la colonne.
#[derive(Clone)]
pub struct ColumnEntry {
    /// Son identifiant (banc : `find` avec cette clé seule).
    pub key: SharedString,
    pub label: SharedString,
    pub icon: Icon,
    /// L'icône de l'entrée courante (pleine) ; la même sans elle.
    pub filled: Option<Icon>,
    pub address: String,
    /// Le clic droit (le menu d'une playlist), à la place du pointeur.
    pub on_menu: Option<Rc<OnMenu>>,
    /// Ce que la zone ajoute à la ligne : accueillir un titre qu'on y dépose (`on_drop`, `drag_over`).
    pub dress: Option<Rc<Dress>>,
}

type OnMenu = dyn Fn(gpui::Point<gpui::Pixels>, &mut Window, &mut App);
type Run = dyn Fn(&mut Window, &mut App);
type Dress = dyn Fn(gpui::Stateful<gpui::Div>) -> gpui::Stateful<gpui::Div>;

impl ColumnEntry {
    pub fn new(
        key: impl Into<SharedString>,
        label: impl Into<SharedString>,
        icon: Icon,
        address: impl Into<String>,
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            icon,
            filled: None,
            address: address.into(),
            on_menu: None,
            dress: None,
        }
    }

    pub fn filled(mut self, icon: Icon) -> Self {
        self.filled = Some(icon);
        self
    }

    pub fn on_menu(mut self, on_menu: impl Fn(gpui::Point<gpui::Pixels>, &mut Window, &mut App) + 'static) -> Self {
        self.on_menu = Some(Rc::new(on_menu));
        self
    }

    pub fn dress(mut self, dress: impl Fn(gpui::Stateful<gpui::Div>) -> gpui::Stateful<gpui::Div> + 'static) -> Self {
        self.dress = Some(Rc::new(dress));
        self
    }
}

/// Le geste d'un groupe, au bout de son intertitre (« Importer une playlist »). Repliée, la colonne ne le
/// montre pas : la zone l'offre aussi sur une page.
#[derive(Clone)]
pub struct SectionAction {
    pub key: SharedString,
    pub title: SharedString,
    pub icon: Icon,
    pub run: Rc<Run>,
}

/// Un groupe de lignes, sous son intertitre.
#[derive(Clone, Default)]
pub struct ColumnSection {
    pub title: Option<SharedString>,
    pub entries: Vec<ColumnEntry>,
    pub action: Option<SectionAction>,
}

impl ColumnSection {
    pub fn new(entries: Vec<ColumnEntry>) -> Self {
        Self {
            title: None,
            entries,
            action: None,
        }
    }

    pub fn titled(title: impl Into<SharedString>, entries: Vec<ColumnEntry>) -> Self {
        Self {
            title: Some(title.into()),
            entries,
            action: None,
        }
    }

    pub fn action(
        mut self,
        key: impl Into<SharedString>,
        title: impl Into<SharedString>,
        icon: Icon,
        run: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.action = Some(SectionAction {
            key: key.into(),
            title: title.into(),
            icon,
            run: Rc::new(run),
        });
        self
    }
}

/// Les listes des zones, par préfixe d'adresse.
#[derive(Default)]
struct Zones(Vec<(&'static str, Vec<ColumnSection>)>);

impl Global for Zones {}

/// Pose (ou remplace) la liste d'une zone, pour toute adresse sous `prefix`.
pub fn set_sections(cx: &mut App, prefix: &'static str, sections: Vec<ColumnSection>) {
    let zones = &mut cx.default_global::<Zones>().0;
    zones.retain(|(known, _)| *known != prefix);
    zones.push((prefix, sections));
}

/// La liste à montrer à cette adresse ; `None` : celle de la coquille.
pub fn sections(path: &str, cx: &App) -> Option<Vec<ColumnSection>> {
    let zones = cx.try_global::<Zones>()?;
    let under = |prefix: &str| path == prefix || path.strip_prefix(prefix).is_some_and(|rest| rest.starts_with('/'));
    zones
        .0
        .iter()
        .find(|(prefix, _)| under(prefix))
        .map(|(_, sections)| sections.clone())
}

/// La colonne se redessine quand une zone change sa liste.
pub fn observe<V: 'static>(
    cx: &mut gpui::Context<V>,
    mut on_change: impl FnMut(&mut V, &mut gpui::Context<V>) + 'static,
) -> gpui::Subscription {
    cx.observe_global::<Zones>(move |view, cx| on_change(view, cx))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gpui::test]
    fn a_zone_holds_its_own_addresses_only(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            assert!(sections("/octave", cx).is_none());
            let home = ColumnEntry::new("octave-home", "Accueil", Icon::House, "/octave");
            set_sections(cx, "/octave", vec![ColumnSection::new(vec![home])]);
            assert_eq!(sections("/octave/album/3", cx).map(|found| found.len()), Some(1));
            assert!(sections("/octaves", cx).is_none() && sections("/", cx).is_none());
        });
    }
}
