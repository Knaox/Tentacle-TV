//! L'écran TÉMOIN (`/dev/temoin`, `/dev/temoin/:libraryId`) : une bibliothèque en grille, de bout
//! en bout PAR LE MOTEUR — le MODÈLE d'un écran (demande, attente, refus, vide, images, défilement,
//! thème, textes). Il s'en ira quand `parcourir` aura posé la vraie page des bibliothèques.
use gpui::{Context, IntoElement, Render, ScrollHandle, SharedString, Subscription, Window, div, prelude::*, px, size};
use tentacle_client::{
    CardImageSizes, CardModel, CardsAnswerRemote, CardsIntentRemote, Client, LibraryAnswer, LibraryBrowseState,
    LibraryIntent, RemoteDataAnswer, RemoteDataIntent,
};
use tentacle_gpui_kit::components::{empty_state, error_state, skeleton};
use tentacle_gpui_kit::engine::{Loadable, QueryKey, Refused, Resource};
use tentacle_gpui_kit::images::ImageBox;
use tentacle_gpui_kit::theme::{self, TextScaleExt};
use tentacle_gpui_kit::title_logo;
use tentacle_gpui_kit::{bench, i18n, page, route, session};

/// Les tailles d'image de la page des bibliothèques du web (`PAGE_IMAGES`).
const IMAGES: CardImageSizes = CardImageSizes {
    poster_height: 450,
    banner_height: 1080,
    logo_height: title_logo::FILE_HEIGHT,
    quality: None,
};
const POSTER_WIDTH: f32 = 180.0;
const POSTER_HEIGHT: f32 = 270.0;
/// La fraîcheur de la page (le `staleTime` du web pour une grille).
const FRESH: std::time::Duration = std::time::Duration::from_secs(30);

/// Ce que la page montre : le nom de la bibliothèque, ses premières cartes, leur nombre.
#[derive(Clone)]
struct Shelf {
    name: String,
    cards: Vec<CardModel>,
    total: i64,
}

pub struct WitnessPage {
    library_id: Option<String>,
    shelf: Resource<Shelf>,
    scroll: ScrollHandle,
    _session: Subscription,
}

/// La demande : les bibliothèques du compte, puis la première page de celle qu'on vise.
async fn shelf(client: Client, wanted: Option<String>) -> Result<Shelf, Refused> {
    let libraries = match client
        .ask(LibraryIntent::RemoteData(RemoteDataIntent::Libraries {}))
        .await?
    {
        LibraryAnswer::RemoteData(RemoteDataAnswer::Libraries(entries)) => entries,
        _ => return Err(Refused::internal()),
    };
    let found = match &wanted {
        Some(id) => libraries.iter().find(|entry| &entry.view.id == id),
        None => libraries.first(),
    };
    let Some(library) = found else {
        return Ok(Shelf {
            name: String::new(),
            cards: Vec::new(),
            total: 0,
        });
    };
    let intent = CardsIntentRemote::BrowseCards {
        library_id: library.view.id.clone(),
        state: Box::new(LibraryBrowseState::default()),
        page_start: Some(0),
        image_sizes: Some(IMAGES),
    };
    match client.ask(LibraryIntent::RemoteCards(intent)).await? {
        LibraryAnswer::RemoteCards(CardsAnswerRemote::BrowseCards(page)) => Ok(Shelf {
            name: library.view.name.clone(),
            cards: page.cards,
            total: page.total,
        }),
        _ => Err(Refused::internal()),
    }
}

impl WitnessPage {
    pub fn new(library_id: Option<String>, cx: &mut Context<Self>) -> Self {
        let key = QueryKey::new("witness.shelf", &library_id);
        let wanted = library_id.clone();
        Self {
            // En cache 30 s : revenir sur la page ne remontre pas ses squelettes.
            shelf: Resource::cached(
                cx,
                key,
                FRESH,
                |page| &mut page.shelf,
                move |client| shelf(client, wanted),
            ),
            library_id,
            scroll: page::scroll(cx),
            // Le compte change (connexion, profil) : la page se redemande.
            _session: session::observe(cx, |page, cx| {
                let wanted = page.library_id.clone();
                page.shelf
                    .reload(cx, |page| &mut page.shelf, move |client| shelf(client, wanted));
            }),
        }
    }
}

fn card(model: &CardModel) -> impl IntoElement {
    let p = theme::palette();
    let year = model
        .item
        .production_year
        .map(|year| year.to_string())
        .unwrap_or_default();
    let address = format!("/media/{}", model.item.id);
    div()
        .id(SharedString::from(format!("card-{}", model.key)))
        .relative()
        .children(bench::probe(format!("card.{}", model.key)))
        .w(px(POSTER_WIDTH))
        .flex_none()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .cursor_pointer()
        .on_click(move |_, _, cx| route::navigate(address.as_str(), cx))
        .child(
            div()
                .w(px(POSTER_WIDTH))
                .h(px(POSTER_HEIGHT))
                .rounded(theme::RADIUS_LG)
                .overflow_hidden()
                .bg(p.surface_2)
                .child(
                    ImageBox::new(
                        SharedString::from(format!("poster-{}", model.key)),
                        model.poster_url.clone(),
                    )
                    .display_size(size(px(POSTER_WIDTH), px(POSTER_HEIGHT)))
                    .rounded(theme::RADIUS_LG),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .child(
                    div()
                        .text_size(px(14.0))
                        .font_weight(theme::WEIGHT_SEMIBOLD)
                        .text_color(p.text_primary)
                        .truncate()
                        .child(model.item.name.clone()),
                )
                .child(div().text_size(px(12.0)).text_color(p.text_tertiary).child(year)),
        )
}

impl Render for WitnessPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let body = match self.shelf.state() {
            Loadable::Loading => div()
                .flex()
                .flex_wrap()
                .gap(px(20.0))
                .children((0..14usize).map(|index| {
                    skeleton(
                        ("witness-skeleton", index),
                        px(POSTER_WIDTH),
                        px(POSTER_HEIGHT),
                        theme::RADIUS_LG,
                    )
                }))
                .into_any_element(),
            Loadable::Failed(refused) => error_state(i18n::tr("common:error"), refused).into_any_element(),
            Loadable::Ready(shelf) if shelf.cards.is_empty() => {
                empty_state(i18n::tr("common:noResults"), shelf.name.clone()).into_any_element()
            }
            Loadable::Ready(shelf) => div()
                .flex()
                .flex_col()
                .gap(px(24.0))
                .child(
                    div()
                        .flex()
                        .items_baseline()
                        .gap(px(12.0))
                        .child(
                            div()
                                .text_scale(theme::DISPLAY_3)
                                .text_color(p.text_primary)
                                .child(shelf.name.clone()),
                        )
                        .child(div().text_color(p.text_secondary).child(shelf.total.to_string())),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(px(20.0))
                        .children(shelf.cards.iter().map(card)),
                )
                .into_any_element(),
        };
        div()
            .id("witness-scroll")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .child(
                div()
                    .pt(theme::TOPNAV_HEIGHT + px(24.0))
                    .px(theme::ROW_GUTTER_DESKTOP)
                    .pb(px(64.0))
                    .child(body),
            )
    }
}

/// Pose les routes du témoin.
pub(crate) fn register(cx: &mut gpui::App) {
    route::register(cx, "/dev/temoin", |_, _, _, cx| {
        cx.new(|cx| WitnessPage::new(None, cx)).into()
    });
    route::register(cx, "/dev/temoin/:libraryId", |_, params, _, cx| {
        let id = params.get("libraryId").cloned();
        cx.new(|cx| WitnessPage::new(id, cx)).into()
    });
}
