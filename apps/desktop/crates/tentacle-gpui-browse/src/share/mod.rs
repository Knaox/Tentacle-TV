//! Le PARTAGE d'une liste (REC-41) — `SharePage.tsx`, `SharedListBody.tsx` du web : la page d'un
//! lien `/share/:token` (Ma liste ou titres likés d'un autre compte du serveur). Le bureau a
//! toujours une session : le visiteur est un MEMBRE (`ShareJoinCard` connecté) — il coche des
//! titres et les ajoute à SA liste (Ma liste pour une liste, ses favoris pour des likés). Une
//! affiche ouvre la vraie fiche ; `/share/:token/:itemId` (la fiche publique du web, dont le seul
//! geste d'un membre est « Ouvrir la fiche ») y mène aussi. Un lien de STATISTIQUES n'a pas encore
//! sa page au bureau : il le dit, et renvoie vers les siennes.
mod add_bar;
mod grid;
mod header;
pub mod link;
mod states;

use std::collections::HashSet;

use gpui::{App, AppContext, Context, IntoElement, Render, Window, div, prelude::*, px};
use tentacle_client::{Client, CommunityAnswer, CommunityIntent, Refused, SharedView, UserDataToggle};
use tentacle_gpui_kit::cards::ask::set_user_data;
use tentacle_gpui_kit::engine::{self, Loadable, Resource};
use tentacle_gpui_kit::i18n::{self, Lang};
use tentacle_gpui_kit::route::{self, Chrome, Route};
use tentacle_gpui_kit::theme::film;
use tentacle_gpui_kit::{page, session};

/// La marge de la page (`5vw`), et où elle commence.
const GUTTER: f32 = 72.0;
const GUTTER_NARROW: f32 = 40.0;

pub fn init(cx: &mut App) {
    route::register_with(cx, "/share/:token", Chrome::Bare, |_, params, _, cx| {
        let token = params.get("token").cloned().unwrap_or_default();
        cx.new(|cx| SharePage::new(token, cx)).into()
    });
    // La fiche publique d'un titre partagé : pour un membre, la vraie fiche (Retour : la liste).
    route::add_guard(cx, |route: &Route, _| {
        item_fiche(&route.path).map(|path| Route::parse(&path))
    });
}

/// `/share/:token/:itemId` → `/media/:itemId` ; toute autre adresse : rien.
fn item_fiche(path: &str) -> Option<String> {
    let rest = path.strip_prefix("/share/")?;
    let (token, item_id) = rest.split_once('/')?;
    (!token.is_empty() && !item_id.is_empty() && !item_id.contains('/')).then(|| format!("/media/{item_id}"))
}

async fn shared_view(client: Client, token: String) -> Result<SharedView, Refused> {
    let lang = match i18n::current_lang() {
        Lang::Fr => "fr",
        Lang::En => "en",
    };
    match client
        .ask(CommunityIntent::ShareView {
            token,
            lang: lang.to_owned(),
        })
        .await?
    {
        CommunityAnswer::ShareView(view) => Ok(*view),
        _ => Err(Refused::internal()),
    }
}

pub struct SharePage {
    token: String,
    view: Resource<SharedView>,
    /// Les titres cochés (leurs identifiants Jellyfin).
    selected: HashSet<String>,
    adding: bool,
    /// « Ajoutés à votre liste » : dit jusqu'au prochain geste.
    added: bool,
    scroll: gpui::ScrollHandle,
}

impl SharePage {
    fn new(token: String, cx: &mut Context<Self>) -> Self {
        let wanted = token.clone();
        Self {
            view: Resource::load(cx, |page| &mut page.view, move |client| shared_view(client, wanted)),
            token,
            selected: HashSet::new(),
            adding: false,
            added: false,
            scroll: page::scroll(cx),
        }
    }

    fn retry(&mut self, cx: &mut Context<Self>) {
        let wanted = self.token.clone();
        self.view = Resource::load(cx, |page| &mut page.view, move |client| shared_view(client, wanted));
        cx.notify();
    }

    fn toggle(&mut self, id: &str, cx: &mut Context<Self>) {
        self.added = false;
        if !self.selected.remove(id) {
            self.selected.insert(id.to_owned());
        }
        cx.notify();
    }

    /// Tout cocher, ou tout décocher si tout l'est déjà.
    fn toggle_all(&mut self, selectable: Vec<String>, cx: &mut Context<Self>) {
        self.added = false;
        self.selected = if self.selected.len() == selectable.len() {
            HashSet::new()
        } else {
            selectable.into_iter().collect()
        };
        cx.notify();
    }

    /// Ajoute les titres cochés à SA liste — Ma liste (`Likes`, le geste des cartes : le moteur y
    /// oublie une remise automatique) ou ses favoris ; chacun pour soi (`allSettled`).
    fn add(&mut self, likes: bool, cx: &mut Context<Self>) {
        let ids: Vec<String> = self.selected.iter().cloned().collect();
        if ids.is_empty() || self.adding {
            return;
        }
        self.adding = true;
        cx.notify();
        let client = engine::client(cx);
        let toggle = if likes {
            UserDataToggle::Favorite
        } else {
            UserDataToggle::Watchlist
        };
        cx.spawn(async move |page, cx| {
            for id in &ids {
                let _ = set_user_data(&client, toggle, id, true).await;
            }
            let _ = page.update(cx, |page, cx| {
                page.adding = false;
                page.added = true;
                page.selected.clear();
                cx.notify();
            });
        })
        .detach();
    }
}

impl Render for SharePage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let whole = f32::from(page::width(window));
        let gutter = if whole > 1100.0 { GUTTER } else { GUTTER_NARROW };
        let width = whole - 2.0 * gutter;
        let (body, bar) = match self.view.state() {
            Loadable::Loading => (states::skeleton(width).into_any_element(), None),
            Loadable::Failed(refused) => {
                let unavailable = refused.code == "server_forbidden";
                (states::error(unavailable, cx).into_any_element(), None)
            }
            Loadable::Ready(SharedView::Stats { .. }) => (states::stats_elsewhere().into_any_element(), None),
            Loadable::Ready(SharedView::List {
                owner_username,
                list_kind,
                items,
                total,
                movies,
                series,
                off_server,
            }) => {
                let likes = list_kind == "likes";
                let counts = header::Counts {
                    total: *total as usize,
                    movies: *movies as usize,
                    series: *series as usize,
                    off_server: *off_server as usize,
                };
                let server = session::view(cx).map(|view| view.server_url).unwrap_or_default();
                // La page prend les couleurs de la première affiche.
                film::show(
                    items.iter().find_map(|item| grid::poster_of(item, &server)).as_deref(),
                    cx,
                );
                let selectable = items.iter().filter(|item| !item.id.is_empty());
                let selectable: Vec<String> = selectable.map(|item| item.id.clone()).collect();
                let body = div()
                    .child(header::header(
                        self,
                        owner_username,
                        likes,
                        &counts,
                        selectable,
                        width,
                        cx,
                    ))
                    .child(if items.is_empty() {
                        states::empty(owner_username).into_any_element()
                    } else {
                        grid::section(self, items, width, cx).into_any_element()
                    });
                let bar = add_bar::bar(self.selected.len(), self.adding, self.added, likes, cx);
                (body.into_any_element(), bar)
            }
        };
        div()
            .id("share-page")
            .relative()
            .size_full()
            .child(
                div()
                    .id("share-scroll")
                    .size_full()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .child(div().px(px(gutter)).pt(page::TOP).pb(px(128.0)).child(body)),
            )
            .children(bar)
    }
}

#[cfg(test)]
mod tests {
    use super::item_fiche;

    #[test]
    fn a_shared_title_opens_its_real_fiche_and_the_list_stays_the_list() {
        assert_eq!(item_fiche("/share/abc/42").as_deref(), Some("/media/42"));
        assert_eq!(item_fiche("/share/abc"), None);
        assert_eq!(item_fiche("/share/abc/"), None);
        assert_eq!(item_fiche("/share//42"), None);
        assert_eq!(item_fiche("/share/abc/42/x"), None);
        assert_eq!(item_fiche("/watchlist"), None);
    }
}
