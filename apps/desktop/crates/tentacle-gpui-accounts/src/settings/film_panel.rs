//! Apparence › « Quand un film est à l'écran » : garder son thème, mélanger, prendre ses couleurs — et de
//! VRAIES affiches de la bibliothèque pour voir la différence tout de suite, sur toute l'app.
use gpui::{
    AnyElement, Context, IntoElement, ParentElement, SharedString, Styled, div, prelude::*, px, relative, size,
};
use tentacle_client::WhatsNewScenePoster;
use tentacle_gpui_kit::components::{TitleSize, Titled as _, title};
use tentacle_gpui_kit::images::ImageBox;
use tentacle_gpui_kit::theme::{self, FilmMode, choice, film, live};
use tentacle_gpui_kit::{bench, i18n, t};

use super::group::framed;
use super::page::SettingsPage;
use super::segmented::{Segment, segmented};

/// L'image qui donne ses couleurs au titre : son décor, à défaut son affiche.
fn picture(poster: &WhatsNewScenePoster) -> &str {
    poster.backdrop_url.as_deref().unwrap_or(&poster.url)
}

impl SettingsPage {
    /// Un titre à l'essai : l'app prend ses couleurs ; le même une seconde fois : elle les rend.
    fn try_film(&mut self, id: &str, cx: &mut Context<Self>) {
        let posters = self.docs.showcase.get().cloned().unwrap_or_default();
        if self.tried.as_deref() == Some(id) {
            self.tried = None;
            film::clear(cx);
        } else if let Some(poster) = posters.iter().find(|poster| poster.id == id) {
            self.tried = Some(id.to_owned());
            film::show(Some(picture(poster)), cx);
        }
        cx.notify();
    }

    fn choose_film_mode(&mut self, mode: FilmMode, cx: &mut Context<Self>) {
        choice::choose_film_mode(mode, cx);
        // Un choix sans film à l'écran ne se verrait pas : le premier titre se prête à l'essai.
        if self.tried.is_none()
            && let Some(first) = self.docs.showcase.get().and_then(|posters| posters.first())
        {
            let id = first.id.clone();
            self.try_film(&id, cx);
        }
        cx.notify();
    }

    fn film_poster(&self, poster: &WhatsNewScenePoster, cx: &mut Context<Self>) -> impl IntoElement {
        let on = self.tried.as_deref() == Some(poster.id.as_str());
        let p = theme::palette();
        let id = poster.id.clone();
        div()
            .id(SharedString::from(format!("settings-film-{id}")))
            .relative()
            .children(bench::probe(format!("settings.film.{id}")))
            .title(t!("mueSettings:film.try", title = poster.title))
            .tab_index(0)
            .min_w_0()
            .w_full()
            .pb(relative(1.5))
            .rounded(px(9.0))
            .cursor_pointer()
            .child(
                div().absolute().inset_0().child(
                    ImageBox::new(format!("settings-film-image-{id}"), Some(poster.url.clone()))
                        .display_size(size(px(110.0), px(165.0)))
                        .rounded(px(9.0)),
                ),
            )
            // L'anneau de la couleur vive, un jour entre lui et l'affiche.
            .when(on, |poster| {
                poster.child(
                    div()
                        .absolute()
                        .inset(px(-4.0))
                        .rounded(px(12.0))
                        .border(px(2.5))
                        .border_color(p.accent),
                )
            })
            .on_click(cx.listener(move |page, _, _, cx| page.try_film(&id, cx)))
    }

    pub(super) fn film_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = theme::palette();
        let page = cx.entity().downgrade();
        let modes = FilmMode::ALL
            .iter()
            .map(|mode| Segment {
                id: mode.id(),
                label: i18n::tr(&format!("mue:film.{}", mode.id())).into(),
            })
            .collect();
        let choice = segmented("filmMode", live::film_mode().id(), modes, move |id, _, cx| {
            if let Some(mode) = FilmMode::from_id(id) {
                page.update(cx, |page, cx| page.choose_film_mode(mode, cx)).ok();
            }
        });
        let posters = self.docs.showcase.get().cloned().unwrap_or_default();
        let shown: Vec<AnyElement> = posters
            .iter()
            .map(|poster| self.film_poster(poster, cx).into_any_element())
            .collect();
        let shelf = if posters.is_empty() {
            let waiting = self.docs.showcase.is_loading();
            div()
                .text_size(px(14.0))
                .text_color(p.text_tertiary)
                .children((!waiting).then(|| t!("mueSettings:film.none")))
        } else {
            div().grid().grid_cols(8).gap(px(9.0)).children(shown)
        };
        let words = div()
            .flex_1()
            .min_w(px(300.0))
            .max_w(px(430.0))
            .child(
                title(t!("mueSettings:panels.filmColors"), TitleSize::D2)
                    .max_width(px(430.0))
                    .lines(2),
            )
            .child(
                div()
                    .mt(px(6.0))
                    .text_size(px(15.0))
                    .line_height(px(22.0))
                    .text_color(p.text_secondary)
                    .child(t!("mueSettings:entries.filmColors.description")),
            );
        framed("filmColors")
            .p(px(24.0))
            .child(
                div()
                    .mb(px(18.0))
                    .flex()
                    .flex_wrap()
                    .items_start()
                    .justify_between()
                    .gap(px(14.0))
                    .child(words)
                    .child(choice),
            )
            .child(shelf)
            .into_any_element()
    }
}
