//! LA PAGE D'UNE PERSONNE (`/person/:personId`) : son nom géant, sa vie, la frise de ses titres dans la
//! bibliothèque (le moteur : `library.personView`), son portrait et sa biographie repliable, puis ce que
//! les extensions connaissent d'autre d'elle (`external`).
mod external;
mod hero;
mod titles;

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    Context, IntoElement, Render, ScrollHandle, SharedString, Subscription, Task, Window, canvas, div, point,
    prelude::*, px, size,
};
use tentacle_client::{PersonTitle, PersonView};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, error_state, skeleton};
use tentacle_gpui_kit::engine::{self, Loadable, QueryKey, Resource};
use tentacle_gpui_kit::images::ImageBox;
use tentacle_gpui_kit::theme::{self, Skin, extract, film};
use tentacle_gpui_kit::{comeback, i18n, page, session};

use crate::ask;
use crate::media::episode_list::ListTop;
use crate::media::geometry::{Geometry, PAD_LEFT, PAD_RIGHT};
use crate::media::section;

/// La fraîcheur de la page (`usePersonPage` : 5 min).
const FRESH: std::time::Duration = std::time::Duration::from_secs(300);

pub struct PersonPage {
    person_id: String,
    /// Le métier par lequel on arrive (`?role=Director`) : il accompagne la demande aux extensions.
    role: Option<String>,
    view: Resource<PersonView>,
    /// L'identifiant de la personne aimée chez le serveur ; `Loading` : pas encore su.
    liked: Resource<Option<f64>>,
    liked_for: Option<String>,
    like_pending: bool,
    biography_open: bool,
    scroll: ScrollHandle,
    /// Ses titres dans l'ordre des années, et la couleur de chacun (`extract::stream`, la tâche gardée).
    titles: Vec<PersonTitle>,
    skins: Vec<Option<Skin>>,
    _reading: Option<Task<()>>,
    /// Où commencent la frise et « Tous ses rôles » dans la page.
    list_top: ListTop,
    elsewhere_top: Rc<Cell<Option<f32>>>,
    _session: Subscription,
    _arriving: Subscription,
}

impl PersonPage {
    pub fn new(person_id: String, role: Option<String>, cx: &mut Context<Self>) -> Self {
        let wanted = person_id.clone();
        Self {
            view: Resource::cached(
                cx,
                QueryKey::new("detail.person", &person_id),
                FRESH,
                |page| &mut page.view,
                move |client| ask::person_view(client, wanted),
            ),
            liked: Resource::idle(),
            liked_for: None,
            like_pending: false,
            biography_open: false,
            scroll: page::scroll(cx),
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
            _arriving: crate::media::state::refresh_on_notify(cx),
            person_id,
            role,
        }
    }

    /// Range les titres arrivés, et lit la couleur de leurs affiches.
    fn sync_titles(&mut self, person: &PersonView, cx: &mut Context<Self>) {
        if self.titles.len() == person.titles.len() && !self.titles.is_empty() {
            return;
        }
        self.titles = titles::in_time(&person.titles);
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
        self.liked = Resource::load(
            cx,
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

/// Le portrait, et la biographie repliée sur ce que le moteur dit (`folded`).
fn portrait(page: &PersonPage, person: &PersonView, cx: &mut Context<PersonPage>) -> Option<gpui::Div> {
    let p = theme::palette();
    let profile = &person.profile;
    if profile.biography.is_empty() && person.image_url.is_none() {
        return None;
    }
    let open = page.biography_open;
    let shown = if open {
        profile.biography.len()
    } else {
        (profile.folded as usize).max(1)
    };
    let paragraphs = profile.biography.iter().take(shown).enumerate().map(|(index, text)| {
        let last = !open && profile.foldable && index + 1 == shown;
        div()
            .when(last, |paragraph| paragraph.line_clamp(5).text_ellipsis())
            .child(text.clone())
    });
    let (width, height, radius) = (200.0, 300.0, px(14.0));
    let picture = person.image_url.clone().map(|url| {
        div()
            .flex_none()
            .w(px(width))
            .h(px(height))
            .rounded(radius)
            .bg(p.surface_2)
            .child(
                ImageBox::new(SharedString::from(format!("person-portrait-{}", person.id)), Some(url))
                    .display_size(size(px(width), px(height)))
                    .rounded(radius),
            )
    });
    let story = (!profile.biography.is_empty()).then(|| {
        div()
            .flex_1()
            .min_w_0()
            .max_w(px(680.0))
            .flex()
            .flex_col()
            .items_start()
            .gap(px(12.0))
            .text_size(px(16.0))
            .line_height(px(25.5))
            .text_color(p.text_secondary)
            .children(paragraphs)
            .when(profile.foldable, |story| {
                story.child(
                    Button::new(
                        "person.biography-toggle",
                        i18n::tr(if open { "common:showLess" } else { "common:showMore" }),
                    )
                    .variant(ButtonVariant::Soft)
                    .size(ButtonSize::Small)
                    .on_click(cx.listener(|page, _, _, cx| page.toggle_biography(cx))),
                )
            })
    });
    Some(section::section(
        i18n::tr("media:personBiography"),
        None,
        div()
            .flex()
            .items_start()
            .gap(px(28.0))
            .children(picture)
            .children(story),
    ))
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
        film::show(person.backdrop_url.as_deref().or(first.as_deref()), cx);
        let elsewhere = external::section(person, self.role.as_deref(), 178.0, window, cx);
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
            .children(portrait(self, person, cx).map(|story| story.mt(px(24.0))))
            .children(elsewhere.map(|section| {
                div()
                    .relative()
                    .mt(px(section::GAP))
                    .child(probe)
                    .child(section::framed(section))
            }))
    }
}

/// L'attente, à la forme de la page.
fn waiting() -> gpui::Div {
    let block = |id: &'static str, width: f32, height: f32| skeleton(id, px(width), px(height), px(14.0));
    div()
        .pl(px(PAD_LEFT))
        .pr(px(PAD_RIGHT))
        .flex()
        .flex_col()
        .gap(px(56.0))
        .child(block("person-skeleton-name", 560.0, 130.0))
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
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::text::begin(window);
        let geometry = Geometry::of(window);
        let body = match self.view.state() {
            Loadable::Loading => waiting().into_any_element(),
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
            .id("person-scroll")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .child(div().w_full().pt(px(70.0)).pb(px(110.0)).child(body))
    }
}
