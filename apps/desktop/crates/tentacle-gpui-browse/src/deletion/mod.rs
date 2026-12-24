//! SUPPRIMER DES TITRES — `useDeletionMode`, `useDeletionSelection`, et leurs deux hôtes du web :
//! `useLibraryDeletionMode` (une bibliothèque : « Tout sélectionner » porte sur la bibliothèque filtrée
//! ENTIÈRE, même filtres et même tri que la grille) et `useSearchDeletionMode` (les onglets d'un seul
//! type de la recherche : les résultats affichés). « Sélectionner » met chaque affiche sous un repère ;
//! un clic coche, Maj + clic coche la plage ; Échap quitte. Les droits, le relevé, la sélection et la
//! suppression sont au MOTEUR (`library.deletion*`) : l'hôte dit ce que le relevé couvre et oublie ses
//! cartes parties ; tout le reste est ici, le même pour les deux.
mod bar;
mod dialog;
mod marks;
mod run;
mod summary;

use std::collections::HashMap;

use gpui::{App, Context, Subscription};
use tentacle_client::{
    Client, DeletableEntry, DeletionAnswer, DeletionGesture, DeletionIntent, DeletionScope, LibraryAnswer,
    LibraryIntent, Refused,
};
use tentacle_gpui_kit::components::modal;
use tentacle_gpui_kit::engine::{self, QueryKey, Resource};

pub(crate) use bar::{select_chip, selection_bar};
pub(crate) use marks::{selectable_grid, selectable_line};
pub(crate) use run::DeletionRun;

/// Ce que l'écran qui accueille le mode lui donne.
pub(crate) trait DeletionHost: Sized + 'static {
    fn deletion(&self) -> &Deletion;
    fn deletion_mut(&mut self) -> &mut Deletion;
    /// Ce que le relevé couvre (la bibliothèque filtrée, les résultats) ; `None` : rien à relever.
    fn deletion_scope(&self, cx: &App) -> Option<DeletionScope>;
    /// Des titres sont partis : la grille et ses nombres les oublient.
    fn forget_cards(&mut self, removed: &[String], cx: &mut Context<Self>);
    /// Le mode s'ouvre ou se ferme (une barre d'outils à redessiner).
    fn deletion_toggled(&mut self, _cx: &mut Context<Self>) {}
    /// L'ordre de l'écran, quand ce n'est pas celui du relevé (une bibliothèque rangée par couleur).
    fn shown_order(&self, _cx: &App) -> Option<Vec<String>> {
        None
    }
    /// Une précision sur ce que « Tout sélectionner » couvre (recherche plafonnée).
    fn deletion_note(&self) -> Option<String> {
        None
    }
}

async fn deletion(client: &Client, intent: DeletionIntent) -> Result<DeletionAnswer, Refused> {
    match client.ask(LibraryIntent::Deletion(intent)).await? {
        LibraryAnswer::Deletion(answer) => Ok(answer),
        _ => Err(Refused::internal()),
    }
}

/// Ce compte peut-il supprimer dans cette bibliothèque (ou, sans elle, quelque part) ? Un refus : non.
async fn allowed_in(client: Client, library_id: Option<String>) -> Result<bool, Refused> {
    let somewhere = library_id.is_none();
    Ok(match deletion(&client, DeletionIntent::Rights { library_id }).await {
        Ok(DeletionAnswer::Rights(view)) if somewhere => view.allowed_somewhere,
        Ok(DeletionAnswer::Rights(view)) => view.allowed_here == Some(true),
        _ => false,
    })
}

fn rights_key(library_id: &Option<String>) -> QueryKey {
    QueryKey::new("deletion.rights", library_id)
}

/// Le droit dans la bibliothèque qu'on vise : seul à manquer, il retenait une page déjà prête.
pub(crate) fn prepare(library_id: &str, cx: &mut gpui::App) {
    const FRESH: std::time::Duration = std::time::Duration::from_secs(30);
    let library = Some(library_id.to_owned());
    engine::prefetch(cx, rights_key(&library), FRESH, move |client| {
        allowed_in(client, library)
    });
}

/// Ce qu'une affiche montre dans son coin en mode sélection (`SelectMark`).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mark {
    Selected,
    Unselected,
    /// Jellyfin ne laisse pas ce compte supprimer ce titre.
    Locked,
    /// Le verdict n'est pas encore arrivé.
    Pending,
}

/// Le mode sélection d'un hôte.
pub(crate) struct Deletion {
    allowed: Resource<bool>,
    /// La pastille est posée (dans la barre de la bibliothèque, une fois le droit connu).
    pub slot_set: bool,
    pub active: bool,
    /// Le relevé : chaque titre couvert, dans l'ordre de la grille.
    entries: Option<HashMap<String, DeletableEntry>>,
    order: Vec<String>,
    failed: bool,
    /// Les titres cochés, dans l'ordre où ils l'ont été (le moteur les tient, on les lit).
    selected: Vec<String>,
    /// Les titres de la confirmation, figés à son ouverture, et où en est leur suppression (`run.rs`).
    frozen: Vec<DeletableEntry>,
    run: Option<run::RunView>,
    _progress: Option<Subscription>,
    /// Chaque relevé en ouvre une nouvelle : une réponse d'avant ne vaut plus.
    generation: u64,
    _escape: Option<Subscription>,
}

impl Deletion {
    /// `library_id` : le droit dans CETTE bibliothèque ; `None` : quelque part (la recherche).
    pub fn new<V: DeletionHost>(library_id: Option<String>, cx: &mut Context<V>) -> Self {
        // Le droit d'une visite d'avant se montre, puis se redemande : il ne retient pas l'arrivée.
        let allowed = Resource::remembered(
            cx,
            rights_key(&library_id),
            |host: &mut V| &mut host.deletion_mut().allowed,
            move |client| allowed_in(client, library_id),
        );
        Self {
            allowed,
            slot_set: false,
            active: false,
            entries: None,
            order: Vec::new(),
            failed: false,
            selected: Vec::new(),
            frozen: Vec::new(),
            run: None,
            _progress: None,
            generation: 0,
            _escape: None,
        }
    }

    pub fn allowed(&self) -> bool {
        self.allowed.get().copied().unwrap_or(false)
    }

    pub fn mark_of(&self, id: &str) -> Mark {
        if self.selected.iter().any(|known| known == id) {
            return Mark::Selected;
        }
        match self.entries.as_ref().map(|entries| entries.get(id)) {
            None => Mark::Pending,
            Some(Some(entry)) if entry.can_delete => Mark::Unselected,
            Some(_) => Mark::Locked,
        }
    }

    /// Ce que « tout sélectionner » cocherait.
    fn selectable_count(&self) -> usize {
        self.entries
            .as_ref()
            .map_or(0, |entries| entries.values().filter(|entry| entry.can_delete).count())
    }

    /// Les titres cochés, dans l'ordre de la grille (ce que la confirmation montre).
    fn selected_entries(&self) -> Vec<DeletableEntry> {
        let Some(entries) = &self.entries else {
            return Vec::new();
        };
        self.order
            .iter()
            .filter(|id| self.selected.contains(id))
            .filter_map(|id| entries.get(id).cloned())
            .collect()
    }
}

/// Les gestes du mode, les mêmes pour tout hôte.
pub(crate) trait DeletionOps: DeletionHost {
    /// « Sélectionner » : le mode s'ouvre, la sélection du moteur repart de rien, le relevé part.
    fn enter_deletion(&mut self, cx: &mut Context<Self>) {
        let page = cx.entity().downgrade();
        // Échap quitte, sauf quand une modale (la confirmation) l'attend ; la touche s'écoute en amont.
        let escape = App::intercept_keystrokes(cx, move |event, _, cx| {
            if event.keystroke.key == "escape" && !modal::is_open(cx) {
                tentacle_gpui_kit::comeback::escape_spent();
                let _ = page.update(cx, |page, cx| page.exit_deletion(cx));
            }
        });
        let deletion = self.deletion_mut();
        deletion.active = true;
        deletion.selected.clear();
        deletion._escape = Some(escape);
        self.select(DeletionGesture::Clear, cx);
        self.index_deletable(cx);
        self.deletion_toggled(cx);
        cx.notify();
    }

    fn exit_deletion(&mut self, cx: &mut Context<Self>) {
        let deletion = self.deletion_mut();
        (deletion.active, deletion.entries, deletion.failed) = (false, None, false);
        deletion.selected.clear();
        deletion.order.clear();
        deletion._escape = None;
        self.select(DeletionGesture::Clear, cx);
        self.deletion_toggled(cx);
        cx.notify();
    }

    /// Le relevé de ce que l'hôte couvre (à l'ouverture, et à chaque changement de ses filtres).
    fn index_deletable(&mut self, cx: &mut Context<Self>) {
        if !self.deletion().active {
            return;
        }
        let Some(scope) = self.deletion_scope(cx) else {
            return;
        };
        let deletion = self.deletion_mut();
        deletion.generation += 1;
        deletion.failed = false;
        let generation = deletion.generation;
        let client = engine::client(cx);
        cx.spawn(async move |page, cx| {
            let answer = deletion_answer(&client, scope).await;
            let _ = page.update(cx, |page, cx| {
                if page.deletion().generation != generation {
                    return;
                }
                match answer {
                    Some(index) => {
                        let shown = page.shown_order(cx);
                        let deletion = page.deletion_mut();
                        deletion.order = index.iter().map(|entry| entry.id.clone()).collect();
                        // L'écran a son ordre à lui : la plage le suit ; ce qu'il ne montre pas encore vient après.
                        if let Some(shown) = shown {
                            let rank: HashMap<&String, usize> = shown.iter().zip(0..).collect();
                            deletion
                                .order
                                .sort_by_key(|id| rank.get(id).copied().unwrap_or(usize::MAX));
                        }
                        let present = deletion.order.clone();
                        deletion.entries = Some(index.into_iter().map(|entry| (entry.id.clone(), entry)).collect());
                        // Le moteur a élagué sa sélection sur le relevé : on la relit.
                        page.select(DeletionGesture::Prune { present }, cx);
                    }
                    None => page.deletion_mut().failed = true,
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Un geste sur la sélection ; le moteur rend la sélection qui en résulte.
    fn select(&mut self, gesture: DeletionGesture, cx: &mut Context<Self>) {
        let client = engine::client(cx);
        cx.spawn(async move |page, cx| {
            if let Ok(DeletionAnswer::Select(selection)) = deletion(&client, DeletionIntent::Select { gesture }).await {
                let _ = page.update(cx, |page, cx| {
                    if page.deletion().active {
                        page.deletion_mut().selected = selection.selected;
                        cx.notify();
                    }
                });
            }
        })
        .detach();
    }

    /// Des titres sont partis : ils quittent la grille, le relevé et la sélection.
    fn forget_removed(&mut self, removed: &[String], cx: &mut Context<Self>) {
        if removed.is_empty() {
            return;
        }
        self.forget_cards(removed, cx);
        let deletion = self.deletion_mut();
        deletion.order.retain(|id| !removed.contains(id));
        deletion.selected.retain(|id| !removed.contains(id));
        if let Some(entries) = &mut deletion.entries {
            entries.retain(|id, _| !removed.contains(id));
        }
        cx.notify();
    }
}

impl<V: DeletionHost> DeletionOps for V {}

/// Le relevé du moteur ; un refus : `None` (la barre propose de relancer).
async fn deletion_answer(client: &Client, scope: DeletionScope) -> Option<Vec<DeletableEntry>> {
    match deletion(client, DeletionIntent::Index { scope }).await {
        Ok(DeletionAnswer::Index(index)) => Some(index.entries),
        _ => None,
    }
}
