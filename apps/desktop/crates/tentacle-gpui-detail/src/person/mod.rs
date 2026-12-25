//! LA PAGE D'UNE PERSONNE (`/person/:personId`) : son nom géant, sa vie, la frise de ses titres dans la
//! bibliothèque (le moteur : `library.personView`), son portrait et sa biographie repliable, puis ce que
//! les extensions connaissent d'autre d'elle (`external`).
mod external;
mod hero;
mod portrait;
mod shape;
mod titles;

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AnyElement, App, Context, IntoElement, Render, ScrollHandle, Subscription, Task, Window, canvas, div, point,
    prelude::*, px,
};
use tentacle_client::{PersonTitle, PersonView};
use tentacle_gpui_kit::cards::density;
use tentacle_gpui_kit::carry::pane::Pane;
use tentacle_gpui_kit::components::{error_state, skeleton};
use tentacle_gpui_kit::engine::{self, Loadable, QueryKey, Resource};
use tentacle_gpui_kit::theme::{Skin, extract, film};
use tentacle_gpui_kit::{comeback, i18n, page, route, session};

use crate::ask;
use crate::media::episode_list::ListTop;
use crate::media::geometry::{Geometry, PAD_LEFT, PAD_RIGHT};
use crate::media::section;

/// La fraîcheur de la page (`usePersonPage` : 5 min).
const FRESH: std::time::Duration = std::time::Duration::from_secs(300);

fn view_key(id: &str) -> QueryKey {
    QueryKey::new("detail.person", &id.to_owned())
}

/// La personne qu'on vise (sa carte de la distribution) : sa page, demandée d'avance.
pub(crate) fn prepare(id: &str, cx: &mut App) {
    let wanted = id.to_owned();
    engine::prefetch(cx, view_key(id), FRESH, move |client| ask::person_view(client, wanted));
}

pub struct PersonPage {
    person_id: String,
    /// Le métier par lequel on arrive (`?role=Director`) : il accompagne la demande aux extensions.
    role: Option<String>,
    view: Resource<PersonView>,
    /// Son nom, que la page d'où l'on vient a remis : il se lit avant qu'elle ne réponde.
    named: Option<gpui::SharedString>,
    /// L'identifiant de la personne aimée chez le serveur ; `Loading` : pas encore su.
    liked: Resource<Option<f64>>,
    liked_for: Option<String>,
    like_pending: bool,
    biography_open: bool,
    scroll: ScrollHandle,
    pane: Pane,
    /// Ses titres dans l'ordre des années, et la couleur de chacun (`extract::stream`, la tâche gardée).
    titles: Vec<PersonTitle>,
    skins: Vec<Option<Skin>>,
    _reading: Option<Task<()>>,
    /// Où commencent la frise et « Tous ses rôles » dans la page.
    list_top: ListTop,
    elsewhere_top: Rc<Cell<Option<f32>>>,
    _session: Subscription,
}

impl PersonPage {
    pub fn new(person_id: String, role: Option<String>, cx: &mut Context<Self>) -> Self {
        let wanted = person_id.clone();
        Self {
            view: Resource::cached(
                cx,
                view_key(&person_id),
                FRESH,
                |page| &mut page.view,
                move |client| ask::person_view(client, wanted),
            )
            .remembering(view_key(&person_id)),
            named: tentacle_gpui_kit::arrival::received(cx, &route::current(cx).path),
            liked: Resource::idle(),
            liked_for: None,
            like_pending: false,
            biography_open: false,
            scroll: page::scroll(cx),
            pane: Pane::new("person-scroll", &page::scroll(cx), Self::content, cx),
            titles: Vec::new(),
            skins: Vec::new(),
            _reading: None,
            list_top: Default::default(),
            elsewhere_top: Default::default(),
            _session: session::observe(cx, |page, cx| {
                let wanted = page.person_id.clone();
                page.view.reload(
                    cx,
                    |page| &mut page.view,
                    move |client| ask::person_view(client, wanted),
                );
            }),
            person_id,
            role,
        }
    }

    /// Range les titres arrivés, et lit la couleur de leurs affiches.
    fn sync_titles(&mut self, person: &PersonView, cx: &mut Context<Self>) {
        if self.titles.len() == person.titles.len() && !self.titles.is_empty() {
            return;
        }
        self.titles = shape::in_time(&person.titles);
        let urls: Vec<Option<String>> = self.titles.iter().map(|title| title.card.image_url.clone()).collect();
        self.skins = (urls.iter()).map(|url| extract::known(url.as_deref()?)).collect();
        let (ranks, wanted): (Vec<usize>, Vec<String>) = (urls.into_iter().enumerate())
            .filter(|(rank, _)| self.skins[*rank].is_none())
            .filter_map(|(rank, url)| Some((rank, url?)))
            .unzip();
        let page = cx.weak_entity();
        self._reading = (!wanted.is_empty()).then(|| {
            extract::stream(wanted, cx, move |found, cx| {
                page.update(cx, |page, cx| {
                    for (at, skin) in found {
                        if let Some(slot) = ranks.get(at).and_then(|rank| page.skins.get_mut(*rank)) {
                            *slot = Some(skin);
                        }
                    }
                    cx.notify();
                })
                .ok();
            })
        });
    }

    fn scroll_to_elsewhere(&mut self, cx: &mut Context<Self>) {
        if let Some(top) = self.elsewhere_top.get() {
            self.scroll.set_offset(point(px(0.0), px(70.0 - top)));
            cx.notify();
        }
    }

    /// « Aimée ? » se demande une fois le nom connu (le serveur la retrouve par son nom).
    fn ensure_liked(&mut self, name: &str, cx: &mut Context<Self>) {
        if name.is_empty() || self.liked_for.as_deref() == Some(name) {
            return;
        }
        self.liked_for = Some(name.to_owned());
        let wanted = name.to_owned();
        self.liked = Resource::remembered(
            cx,
            QueryKey::new("person.liked", &wanted),
            |page| &mut page.liked,
            move |client| ask::person_liked(client, wanted),
        );
    }

    fn toggle_like(&mut self, cx: &mut Context<Self>) {
        let (Some(name), Some(liked)) = (self.liked_for.clone(), self.liked.get().copied()) else {
            return;
        };
        if self.like_pending {
            return;
        }
        self.like_pending = true;
        cx.notify();
        let client = engine::client(cx);
        cx.spawn(async move |page, cx| {
            let done = ask::toggle_person_like(client.clone(), name.clone(), liked)
                .await
                .is_ok();
            let now = match ask::person_liked(client, name).await {
                Ok(id) if done => id,
                _ => liked,
            };
            let _ = page.update(cx, |page, cx| {
                page.liked.set(now);
                page.like_pending = false;
                cx.notify();
            });
        })
        .detach();
    }

    fn toggle_biography(&mut self, cx: &mut Context<Self>) {
        self.biography_open = !self.biography_open;
        cx.notify();
    }
}

impl PersonPage {
    /// La page, la personne connue.
    fn ready(
        &mut self,
        person: &PersonView,
        geometry: &Geometry,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        self.ensure_liked(&person.name, cx);
        self.sync_titles(person, cx);
        comeback::name(person.name.clone(), cx);
        // La page prend les couleurs de son film le mieux noté, à défaut de son premier.
        let first = self.titles.iter().find_map(|title| title.card.image_url.clone());
        film::show_any(&[person.backdrop_url.as_deref(), first.as_deref()], cx);
        let elsewhere = external::section(
            person,
            self.role.as_deref(),
            density::current().scaled(178.0),
            window,
            cx,
        );
        let (place, scrolled) = (self.elsewhere_top.clone(), f32::from(self.scroll.offset().y));
        let probe = canvas(
            move |bounds, _, _| place.set(Some(f32::from(bounds.top()) - scrolled)),
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0()
        .size_full();
        div()
            .child(section::framed(hero::hero(
                self,
                person,
                elsewhere.is_some(),
                geometry,
                window,
                cx,
            )))
            .child(section::framed(titles::frieze(self, geometry, cx)).mt(px(56.0)))
            .children(portrait::portrait(self, person, cx).map(|story| story.mt(px(24.0))))
            .children(elsewhere.map(|section| {
                div()
                    .relative()
                    .mt(px(section::GAP))
                    .child(probe)
                    .child(section::framed(section))
            }))
    }
}

/// L'attente, à la forme de la page ; le nom, si on le sait déjà.
fn waiting(name: Option<&str>, geometry: &Geometry, window: &Window) -> gpui::Div {
    let block = |id: &'static str, width: f32, height: f32| skeleton(id, px(width), px(height), px(14.0));
    div()
        .pl(px(PAD_LEFT))
        .pr(px(PAD_RIGHT))
        .flex()
        .flex_col()
        .gap(px(56.0))
        .child(match name {
            Some(name) => hero::name(name, geometry, window).into_any_element(),
            None => block("person-skeleton-name", 560.0, 130.0).into_any_element(),
        })
        .child(
            div()
                .flex()
                .gap(px(26.0))
                .child(block("person-skeleton-a", 160.0, 240.0))
                .child(block("person-skeleton-b", 160.0, 240.0))
                .child(block("person-skeleton-c", 160.0, 240.0)),
        )
}

impl Render for PersonPage {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        self.pane.element()
    }
}

impl PersonPage {
    /// Ce qui défile, porté d'un bloc (`carry::pane`).
    fn content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        crate::text::begin(window);
        let geometry = Geometry::of(window);
        let body = match self.view.state() {
            Loadable::Loading => waiting(self.named.as_deref(), &geometry, window).into_any_element(),
            Loadable::Failed(refused) => div()
                .pt(px(26.0))
                .child(error_state(i18n::tr("media:personLoadError"), refused))
                .into_any_element(),
            Loadable::Ready(person) => {
                let person = person.clone();
                self.ready(&person, &geometry, window, cx).into_any_element()
            }
        };
        div()
            .w_full()
            .pt(page::TOP)
            .pb(px(110.0))
            .child(body)
            .into_any_element()
    }
}
