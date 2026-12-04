//! L'ACCUEIL (`/`) — `pages/Home.tsx` du web : la bannière « À la une », puis les rangées dans
//! l'ordre du moteur (« Là où vous en étiez », les derniers ajouts de chaque bibliothèque, Ma
//! liste…). La page entière vient du moteur (`homePage`) ; chaque rangée lit ses cartes.
pub(crate) mod hero;
mod mirror;
mod row;

use gpui::{Context, Entity, IntoElement, Render, ScrollHandle, Subscription, Window, div, prelude::*, px};
use tentacle_client::{
    Client, HomePageModel, HomePageState, HomeRowsModel, LibraryAnswer, LibraryIntent, RemoteHomeAnswer,
    RemoteHomeIntent,
};
use tentacle_gpui_kit::cards::{CardShape, CardSize};
use tentacle_gpui_kit::engine::{Loadable, QueryKey, Resource};
use tentacle_gpui_kit::rail::{self, row_skeleton};
use tentacle_gpui_kit::theme::{self, TextScaleExt};
use tentacle_gpui_kit::{components, i18n, page, session};

use crate::ask;
use crate::frame::page_frame;
use hero::HeroBanner;
use row::HomeRow;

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

fn rows_key() -> QueryKey {
    QueryKey::new("home.rows", &())
}

pub struct HomePage {
    page: Resource<HomePageModel>,
    /// Les rangées seules, arrivées d'ordinaire avant la page (la page, arrivée, fait foi).
    early_rows: Resource<HomeRowsModel>,
    /// Les rangées montées pour la page connue (clé de la rangée, sa vue).
    rows: Vec<(String, Entity<HomeRow>)>,
    hero: Option<Entity<HeroBanner>>,
    scroll: ScrollHandle,
    _session: Subscription,
}

impl HomePage {
    pub fn new(cx: &mut Context<Self>) -> Self {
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
            hero: None,
            scroll: page::scroll(cx),
            // Le compte change (connexion, profil) : la page se redemande.
            _session: session::observe(cx, |home, cx| {
                home.rows.clear();
                home.page.reload(cx, |home| &mut home.page, ask::home_page);
                home.early_rows.reload(cx, |home| &mut home.early_rows, home_rows);
            }),
        }
    }

    /// Les rangées de la page connue : une rangée déjà montée (même clé) est gardée telle quelle.
    fn sync_rows(&mut self, cx: &mut Context<Self>) {
        if let Some(model) = self.page.get() {
            let slides = model.hero_slides.clone();
            match &self.hero {
                Some(hero) => hero.update(cx, |hero, cx| hero.set_slides(slides, cx)),
                None => self.hero = Some(cx.new(|cx| HeroBanner::new(slides, cx))),
            }
        }
        // La page entière fait foi ; avant elle, les rangées seules.
        let (rows, density) = match (self.page.get(), self.early_rows.get()) {
            (Some(model), _) => (&model.rows, &model.card_density),
            (None, Some(early)) => (&early.rows, &early.card_density),
            (None, None) => return,
        };
        if rows.len() == self.rows.len() && rows.iter().zip(&self.rows).all(|(row, (key, _))| &row.key == key) {
            return;
        }
        let size = CardSize::from_density(density);
        let rows = rows.clone();
        let mut kept = Vec::with_capacity(rows.len());
        for row in rows {
            let existing = self.rows.iter().find(|(key, _)| key == &row.key).cloned();
            kept.push(existing.unwrap_or_else(|| (row.key.clone(), cx.new(|cx| HomeRow::new(row, size, cx)))));
        }
        self.rows = kept;
    }
}

/// Un état de page entière, centré (`min-h-[60vh]`) : un titre, une phrase.
fn notice(title: String, hint: String, window: &Window) -> gpui::Div {
    let p = theme::palette();
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(12.0))
        .min_h(window.viewport_size().height * 0.6)
        .px(px(24.0))
        .child(
            div()
                .text_scale(theme::HEADING_3)
                .text_color(p.text_primary)
                .child(title),
        )
        .child(
            div()
                .max_w(px(448.0))
                .text_scale(theme::TEXT_SM)
                .text_color(p.text_tertiary)
                .child(hint),
        )
}

impl Render for HomePage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync_rows(cx);
        let body = match self.page.state() {
            // `HomeSkeleton` : la bannière en attente, à sa taille, puis deux rangées.
            Loadable::Loading => {
                let width = rail::page_width(window);
                div()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .px(theme::ROW_GUTTER_DESKTOP)
                            .pb(px(40.0))
                            .child(components::skeleton(
                                "home-skeleton-hero",
                                width - theme::ROW_GUTTER_DESKTOP * 2.0,
                                window.viewport_size().height * 0.76,
                                px(20.0),
                            )),
                    )
                    // Les rangées déjà décrites (`homeRows`) se montrent sous la bannière en attente ;
                    // sinon deux rangées d'attente.
                    .when(self.rows.is_empty(), |page| {
                        page.child(row_skeleton(
                            "home-0",
                            CardShape::Landscape,
                            CardSize::Medium,
                            f32::from(width),
                        ))
                        .child(row_skeleton(
                            "home-1",
                            CardShape::Poster,
                            CardSize::Medium,
                            f32::from(width),
                        ))
                    })
                    .children(self.rows.iter().map(|(_, row)| row.clone()))
                    .into_any_element()
            }
            Loadable::Failed(refused) => {
                components::error_state(i18n::tr("common:contentErrorTitle"), refused).into_any_element()
            }
            Loadable::Ready(model) => match model.state {
                HomePageState::Unavailable => notice(
                    i18n::tr("common:contentErrorTitle"),
                    i18n::tr("common:contentErrorMessage"),
                    window,
                )
                .into_any_element(),
                HomePageState::EmptyLibraries => notice(
                    i18n::tr("common:emptyHomeTitle"),
                    i18n::tr("common:emptyHomeHint"),
                    window,
                )
                .into_any_element(),
                HomePageState::Ready => div()
                    .flex()
                    .flex_col()
                    .pb(px(96.0))
                    .children(self.hero.clone())
                    .children(self.rows.iter().map(|(_, row)| row.clone()))
                    .into_any_element(),
            },
        };
        page_frame(
            "home-scroll",
            &self.scroll,
            div().pt(theme::TOPNAV_HEIGHT).child(body).into_any_element(),
        )
    }
}
