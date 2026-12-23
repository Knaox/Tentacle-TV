//! LA PAGE D'UNE PERSONNE (`/person/:personId`) — `pages/Person.tsx`, `components/person/` : son
//! en-tête (le décor de son titre le mieux noté, son portrait, sa vie), sa biographie repliable,
//! puis ses titres dans la bibliothèque (le moteur : `library.personView`), et dessous ce que les
//! extensions connaissent d'autre d'elle (`external`).
mod decor;
mod external;
mod hero;
mod titles;

use gpui::{Context, IntoElement, Render, ScrollHandle, Subscription, Window, div, prelude::*, px};
use tentacle_client::PersonView;
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, error_state};
use tentacle_gpui_kit::engine::{self, Loadable, QueryKey, Resource};
use tentacle_gpui_kit::theme::{self, TextScaleExt};
use tentacle_gpui_kit::{i18n, page, session};

use crate::ask;
use crate::paint::scrim::ScrimCache;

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
    veil: ScrimCache,
    _session: Subscription,
    _arriving: Subscription,
}

impl PersonPage {
    pub fn new(person_id: String, role: Option<String>, cx: &mut Context<Self>) -> Self {
        let wanted = person_id.clone();
        cx.on_release(|page, cx| page.veil.release(cx)).detach();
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
            veil: ScrimCache::default(),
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

/// La biographie : repliée sur ce que le moteur dit (`folded`, le dernier paragraphe à cinq lignes).
fn biography(page: &PersonPage, person: &PersonView, cx: &mut Context<PersonPage>) -> Option<gpui::Div> {
    let p = theme::palette();
    let profile = &person.profile;
    if profile.biography.is_empty() {
        return None;
    }
    let open = page.biography_open;
    let shown = if open {
        profile.biography.len()
    } else {
        (profile.folded as usize).max(1)
    };
    let paragraphs = profile.biography.iter().take(shown).enumerate().map(|(index, text)| {
        // `text-[15px] leading-relaxed`.
        let paragraph = div()
            .text_size(px(15.0))
            .line_height(px(24.375))
            .text_color(p.text_secondary);
        if !open && profile.foldable && index + 1 == shown {
            paragraph.line_clamp(5).text_ellipsis().child(text.clone())
        } else {
            paragraph.child(text.clone())
        }
    });
    Some(
        div()
            // `max-w-[65ch]` à 16 px.
            .max_w(px(666.5))
            .flex()
            .flex_col()
            .items_start()
            .child(
                div()
                    .text_scale(theme::HEADING_2)
                    .text_color(p.text_primary)
                    .child(i18n::tr("media:personBiography")),
            )
            .child(div().mt(px(12.0)).flex().flex_col().gap(px(12.0)).children(paragraphs))
            .when(profile.foldable, |section| {
                section.child(
                    div().mt(px(6.0)).ml(px(-12.0)).child(
                        Button::new(
                            "person.biography-toggle",
                            i18n::tr(if open { "common:showLess" } else { "common:showMore" }),
                        )
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Small)
                        .on_click(cx.listener(|page, _, _, cx| page.toggle_biography(cx))),
                    ),
                )
            }),
    )
}

impl Render for PersonPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::text::begin(window);
        let p = theme::palette();
        let body = match self.view.state() {
            Loadable::Loading => decor::skeleton_hero(window).into_any_element(),
            Loadable::Failed(refused) => div()
                .pt(px(96.0))
                .child(error_state(i18n::tr("media:personLoadError"), refused))
                .into_any_element(),
            Loadable::Ready(person) => {
                let person = person.clone();
                self.ensure_liked(&person.name, cx);
                // Le nom que le bouton de retour dira d'elle.
                tentacle_gpui_kit::comeback::name(person.name.clone(), cx);
                let veil = decor::veil_image(&mut self.veil, window, cx);
                div()
                    .child(hero::hero(self, &person, veil, window, cx))
                    .child(
                        // `mt-12 space-y-12`.
                        div()
                            .mt(px(48.0))
                            .flex()
                            .flex_col()
                            .gap(px(48.0))
                            .children(biography(self, &person, cx).map(|section| div().px(px(48.0)).child(section)))
                            .child(titles::section(&person, window))
                            .children(external::section(&person, self.role.as_deref(), window, cx)),
                    )
                    .into_any_element()
            }
        };
        div()
            .id("person-scroll")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .bg(p.surface_0)
            .child(
                div()
                    .relative()
                    .w_full()
                    // `pb-20`.
                    .pb(px(80.0))
                    .child(body)
                    .child(decor::back_button()),
            )
    }
}
