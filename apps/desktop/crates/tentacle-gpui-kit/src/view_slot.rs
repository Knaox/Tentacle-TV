//! Les EMPLACEMENTS de vue : un morceau de page dont le dessin vient d'une AUTRE zone, avec des
//! ARGUMENTS — la filmographie hors bibliothèque d'une personne, dessinée par `parcourir` (qui sait
//! les titres hors bibliothèque) sous la page d'une personne (`fiche`). Aucune des deux ne dépend de
//! l'autre : la zone qui sait FOURNIT, la page DEMANDE (le modèle de `settings_slot`, typé).
//!
//! ```ignore
//! // Dans `init` de la zone qui sait :
//! view_slot::provide(cx, "personExternal", |person: &PersonAsk, window, cx| Some(section(person, window, cx)));
//! // Dans la page :
//! let section = view_slot::render("personExternal", &person, window, cx);
//! ```
//! Sans zone déclarée, ou des arguments d'un autre type que ceux fournis : rien — jamais une panique.
use std::any::Any;
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

use gpui::{AnyElement, App, Global, Window};

/// L'emplacement où une EXTENSION prend place hors de ses pages (`ExtensionSlot`), fourni par la zone des extensions.
pub const EXTENSION: &str = "extension.slot";

/// Un lieu de l'app où une extension peut poser une vue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotPlace {
    Home,
    Title,
    Search,
}

/// Le lieu, et ce que la vue doit savoir de lui (ses paramètres).
#[derive(Clone, Debug, PartialEq)]
pub struct ExtensionSlot {
    pub place: SlotPlace,
    pub params: BTreeMap<String, String>,
    /// Une seule extension (son identifiant) ; `None` : toutes celles qui ont une vue pour ce lieu.
    pub plugin: Option<String>,
}

impl ExtensionSlot {
    /// L'accueil, à la place de la rangée de CETTE extension (`on_home` : celles qui en ont une).
    pub fn home(plugin: &str) -> Self {
        Self {
            plugin: Some(plugin.to_owned()),
            ..Self::of(SlotPlace::Home, &[])
        }
    }

    /// La fiche d'un titre ; `title` : sa clé (« movie:603 », « tv:1399 ») ; `item` : son identifiant Jellyfin.
    pub fn title(title: &str, item: &str) -> Self {
        Self::of(SlotPlace::Title, &[("title", title), ("item", item)])
    }

    /// Sous les résultats de cette recherche.
    pub fn search(query: &str) -> Self {
        Self::of(SlotPlace::Search, &[("q", query)])
    }

    fn of(place: SlotPlace, params: &[(&str, &str)]) -> Self {
        let params = params
            .iter()
            .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()));
        Self {
            place,
            params: params.collect(),
            plugin: None,
        }
    }
}

/// Les extensions qui posent une vue sur l'accueil, dans leur ordre.
#[derive(Default)]
struct OnHome(Vec<String>);

impl Global for OnHome {}

/// La zone des extensions dit lesquelles posent une vue sur l'accueil.
pub fn set_on_home(cx: &mut App, plugins: Vec<String>) {
    cx.set_global(OnHome(plugins));
}

pub fn on_home(cx: &App) -> Vec<String> {
    cx.try_global::<OnHome>().map(|home| home.0.clone()).unwrap_or_default()
}

type Render<A> = Rc<dyn Fn(&A, &mut Window, &mut App) -> Option<AnyElement>>;

#[derive(Default)]
struct Slots(HashMap<&'static str, Box<dyn Any>>);

impl Global for Slots {}

/// Une zone fournit le dessin de l'emplacement `id`, pour des arguments de type `A` (la dernière
/// déclarée l'emporte).
pub fn provide<A: 'static>(
    cx: &mut App,
    id: &'static str,
    render: impl Fn(&A, &mut Window, &mut App) -> Option<AnyElement> + 'static,
) {
    let render: Render<A> = Rc::new(render);
    cx.default_global::<Slots>().0.insert(id, Box::new(render));
}

/// Le dessin de l'emplacement `id` pour ces arguments, s'il est fourni et qu'il a quelque chose à montrer.
pub fn render<A: 'static>(id: &str, args: &A, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
    let render = cx
        .try_global::<Slots>()?
        .0
        .get(id)?
        .downcast_ref::<Render<A>>()?
        .clone();
    render(args, window, cx)
}
