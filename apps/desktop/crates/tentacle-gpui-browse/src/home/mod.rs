//! L'ACCUEIL (`/`) : LA SCÈNE (la bannière et « Reprendre » n'en font qu'une, `scene/`), puis les rangées
//! dans l'ordre du moteur (les derniers ajouts de chaque bibliothèque, Ma liste…). La page entière vient du
//! moteur (`homePage`) ; chaque rangée lit ses cartes. Le décor de la scène passe SOUS la colonne.
mod far;
mod few;
mod mirror;
mod row;
pub(crate) mod scene;

pub(crate) use row::cache_key as row_key;

use gpui::{AnyElement, Context, Entity, IntoElement, Render, Subscription, Window, div, prelude::*, px};
use tentacle_client::{
    Client, HomePageModel, HomePageState, HomeRowModel, HomeRowSource, HomeRowsModel, LibraryAnswer, LibraryIntent,
    RemoteHomeAnswer, RemoteHomeIntent,
};
use tentacle_gpui_kit::cards::{CardShape, CardSize};
use tentacle_gpui_kit::carry::{carry_whole, pane::Pane};
use tentacle_gpui_kit::engine::{Loadable, QueryKey, Resource};
use tentacle_gpui_kit::paint::ambient::{self, Backdrop};
use tentacle_gpui_kit::paint::shore;
use tentacle_gpui_kit::rail::{self, row_skeleton};
use tentacle_gpui_kit::theme::{Scope, scoped};
use tentacle_gpui_kit::view_slot::{self, ExtensionSlot};
use tentacle_gpui_kit::{components, first_screen, i18n, page, session};

use crate::ask;
use row::HomeRow;
use scene::Scene;

/// Le haut d'une page sans scène (`.top`).
const TOP: gpui::Pixels = page::TOP;
/// La fraîcheur de la page (le `staleTime` du web pour l'accueil).
const FRESH: std::time::Duration = std::time::Duration::from_secs(30);

/// Les rangées décrites seules (`homeRows`) : demandées EN MÊME TEMPS que la page entière, elles
/// montent les rangées — et leurs cartes partent — sans attendre la bannière (D-32).
async fn home_rows(client: Client) -> Result<HomeRowsModel, tentacle_gpui_kit::engine::Refused> {
    match client
        .ask(LibraryIntent::RemoteHome(RemoteHomeIntent::HomeRows {}))
        .await?
    {
        LibraryAnswer::RemoteHome(RemoteHomeAnswer::HomeRows(rows)) => Ok(rows),
        _ => Err(tentacle_gpui_kit::engine::Refused::internal()),
    }
}

/// La rangée « Là où vous en étiez » : la scène la porte, elle n'est plus une rangée.
fn is_resume(row: &HomeRowModel) -> bool {
    row.source == HomeRowSource::Resume
}

fn rows_key() -> QueryKey {
    QueryKey::new("home.rows", &())
}

pub struct HomePage {
    page: Resource<HomePageModel>,
    /// Les rangées seules, arrivées d'ordinaire avant la page (la page, arrivée, fait foi).
    early_rows: Resource<HomeRowsModel>,
    /// Les rangées montées pour la page connue (clé de la rangée, sa vue).
    rows: Vec<(String, Entity<HomeRow>)>,
    /// Où est chacune dans la page : loin de l'écran, elle ne se dessine pas (`far`).
    far: far::FarRows,
    /// Combien de rangées sont montées (`few`) : les suivantes, à l'approche.
    few: few::Few,
    scene: Entity<Scene>,
    _scene: Subscription,
    /// Son cadre : elle défile sans se reconstruire, ses rangées non plus.
    pane: Pane,
    /// Ses rangées suivent ce que le moteur a dit (`sync_rows`).
    synced: bool,
    _session: Subscription,
}

impl HomePage {
    pub fn new(cx: &mut Context<Self>) -> Self {
        // Le décor de la scène passe sous la colonne, et reste sombre en clair (`scene/view.rs`).
        page::claim_dark_scene(cx);
        let scene = cx.new(Scene::new);
        Self {
            // L-7 : au lancement, le dernier contenu connu (miroir du moteur) d'un trait, le réseau ensuite.
            page: Resource::mirrored(
                cx,
                QueryKey::new("home.page", &()),
                mirror::page(),
                FRESH,
                |home: &mut Self| &mut home.page,
                ask::home_page,
            ),
            early_rows: Resource::mirrored(
                cx,
                rows_key(),
                mirror::rows(),
                FRESH,
                |home: &mut Self| &mut home.early_rows,
                home_rows,
            ),
            rows: Vec::new(),
            far: Default::default(),
            few: few::Few::new(cx),
            // La scène sait seule si elle a de quoi se montrer : la page se redessine avec elle.
            _scene: cx.observe(&scene, |_, _, cx| cx.notify()),
            scene,
            pane: Pane::vertical("home-scroll", &page::scroll(cx), Self::content, cx),
            synced: false,
            // Le compte change (connexion, profil) : la page se redemande.
            _session: session::observe(cx, |home, cx| {
                home.rows.clear();
                home.scene.update(cx, |scene, cx| scene.forget(cx));
                home.page.reload(cx, |home| &mut home.page, ask::home_page);
                home.early_rows.reload(cx, |home| &mut home.early_rows, home_rows);
            }),
        }
    }

    /// Les rangées de la page connue : une rangée déjà montée (même clé) est gardée telle quelle.
    fn sync_rows(&mut self, cx: &mut Context<Self>) {
        let early = self.early_rows.get().map(|early| early.rows.iter().any(is_resume));
        self.scene.update(cx, |scene, cx| {
            match (self.page.get(), early) {
                (Some(model), _) => scene.set_page(model, cx),
                (None, Some(resume)) => scene.show_resume(resume, cx),
                (None, None) => {}
            }
            scene.refresh(cx);
        });
        // La page entière fait foi ; avant elle, les rangées seules.
        let (rows, density) = match (self.page.get(), self.early_rows.get()) {
            (Some(model), _) => (&model.rows, &model.card_density),
            (None, Some(early)) => (&early.rows, &early.card_density),
            (None, None) => return,
        };
        let latest = rows.iter().filter(|row| row.source == HomeRowSource::Latest).count();
        let most = few::cards(latest);
        let rows = rows.iter().filter(|row| !is_resume(row));
        let rows: Vec<HomeRowModel> = self.few.take(rows).cloned().collect();
        for (_, row) in &self.rows {
            row.update(cx, |row, cx| row.set_most(most, cx));
        }
        if rows.len() == self.rows.len() && rows.iter().zip(&self.rows).all(|(row, (key, _))| &row.key == key) {
            return;
        }
        let size = CardSize::from_density(density);
        let mut kept = Vec::with_capacity(rows.len());
        for row in rows {
            let existing = self.rows.iter().find(|(key, _)| key == &row.key).cloned();
            kept.push(existing.unwrap_or_else(|| (row.key.clone(), cx.new(|cx| HomeRow::new(row, size, most, cx)))));
        }
        self.rows = kept;
    }
}

/// Un état de page entière, au milieu : un titre, une phrase.
fn notice(title: String, hint: String, window: &Window) -> gpui::Div {
    middle(window).child(components::empty_state(title, hint))
}

/// Ce que les extensions posent sur l'accueil, à la suite des rangées ; rien si aucune n'a rien à dire.
fn extensions(window: &mut Window, cx: &mut gpui::App) -> Option<gpui::Div> {
    let slot = view_slot::render(view_slot::EXTENSION, &ExtensionSlot::home(), window, cx)?;
    Some(div().pl(rail::GUTTER_LEFT).pr(rail::GUTTER_RIGHT).child(slot))
}

/// Le milieu d'une page qui n'a rien d'autre à montrer.
fn middle(window: &Window) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .min_h(page::height(window) - TOP * 2.0)
        .pl(rail::GUTTER_LEFT)
        .pr(rail::GUTTER_RIGHT)
}

impl HomePage {
    /// La scène (ou son attente), puis les rangées, après la colonne.
    fn body(&self, window: &mut Window, cx: &mut Context<Self>) -> gpui::Div {
        let loading = self.page.is_loading();
        let empty = self.scene.read(cx).is_empty();
        if !empty || !(loading || self.scene.read(cx).waiting(cx)) {
            first_screen::report_ready("/");
        }
        let scene = match (empty, loading || self.scene.read(cx).waiting(cx)) {
            (false, _) => Some(carry_whole(self.scene.clone().into()).into_any_element()),
            (true, true) => Some(scoped(Scope::Dark, || scene::skeleton(window)).into_any_element()),
            (true, false) => None,
        };
        // La scène se fond dans l'aplat ; sans elle, la page garde ses lumières.
        ambient::set_backdrop(
            if scene.is_some() {
                Backdrop::Plain
            } else {
                Backdrop::Ours
            },
            cx,
        );
        let top = if scene.is_some() { px(56.0) } else { TOP };
        let width = f32::from(rail::page_width(window));
        let waiting = loading && self.rows.is_empty();
        let skeletons = ["home-0", "home-1"]
            .into_iter()
            .filter(|_| waiting)
            .map(|id| row_skeleton(id, CardShape::Poster, CardSize::Medium, width));
        let shore = scene.as_ref().and_then(|_| shore::below(window));
        let shore = shore.map(|shore| tentacle_gpui_kit::motion::aside::behind(shore, cx));
        div().flex().flex_col().children(scene).children(shore).child(
            div()
                .flex()
                .flex_col()
                .pl(page::bleed())
                .pr(page::bleed_right())
                .pt(top)
                .pb(px(96.0))
                .children(skeletons)
                .children(self.rows.iter().map(|(key, row)| self.far.row(key, row, window, cx)))
                .children(self.few.more(cx))
                .children(extensions(window, cx).filter(|_| !waiting && self.few.whole())),
        )
    }
}

impl Render for HomePage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.pane.element()
    }
}

impl HomePage {
    fn content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        // Refaite pour ce qu'elle porte (le décor avance trente fois par seconde, une carte s'ouvre), elle n'a rien appris.
        if window.told_anew() || !std::mem::replace(&mut self.synced, true) {
            self.sync_rows(cx);
        }
        let placed = |state: gpui::AnyElement| {
            // La page dit ce qu'il en est : l'ouverture peut y entrer.
            first_screen::report_ready("/");
            div()
                .pl(page::bleed())
                .pr(page::bleed_right())
                .pt(TOP)
                .child(state)
                .into_any_element()
        };
        match self.page.state() {
            Loadable::Failed(refused) => {
                let problem = components::error_state(i18n::tr("common:contentErrorTitle"), refused);
                placed(middle(window).child(problem).into_any_element())
            }
            Loadable::Ready(HomePageModel {
                state: HomePageState::Unavailable,
                ..
            }) => placed(
                notice(
                    i18n::tr("common:contentErrorTitle"),
                    i18n::tr("common:contentErrorMessage"),
                    window,
                )
                .into_any_element(),
            ),
            Loadable::Ready(HomePageModel {
                state: HomePageState::EmptyLibraries,
                ..
            }) => placed(
                notice(
                    i18n::tr("common:emptyHomeTitle"),
                    i18n::tr("common:emptyHomeHint"),
                    window,
                )
                .into_any_element(),
            ),
            // En attente, ce qui est déjà décrit (`homeRows`) se montre sous la scène en creux.
            _ => self.body(window, cx).into_any_element(),
        }
    }
}
