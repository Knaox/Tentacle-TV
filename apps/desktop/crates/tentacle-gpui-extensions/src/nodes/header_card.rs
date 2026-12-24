//! L'en-tête en CARTE : un en-tête avec surtitre posé DANS une page (le meilleur résultat d'une recherche). La carte est
//! le territoire de son titre : ses couleurs, son décor fondu à droite, l'affiche, le titre en grand, ses faits, ses
//! gestes. Et l'en-tête COMPACT d'une feuille qui porte déjà le nom (une personne).
use gpui::{Context, Div, Rgba, Stateful, div, linear_color_stop, linear_gradient, prelude::*, px, relative, size};
use tentacle_client::{ViewAction, ViewBadge, ViewImage, ViewLogo, ViewTextStyle, ViewTone};
use tentacle_gpui_kit::components::{TitleSize, title};
use tentacle_gpui_kit::theme::{self, Scope, WEIGHT_650};

use super::scene::facts_line;
use crate::pane::Pane;
use crate::{look, media};

/// Ce qu'un en-tête en carte montre (tiré du nœud `header`).
pub(super) struct HeaderCard<'a> {
    pub eyebrow: &'a str,
    pub title: &'a str,
    pub subtitle: Option<&'a str>,
    pub image: Option<&'a ViewImage>,
    pub backdrop: Option<&'a ViewImage>,
    pub meta: &'a [String],
    pub text: Option<&'a str>,
    pub badges: &'a [ViewBadge],
    pub logos: &'a [ViewLogo],
    pub open: Option<&'a ViewAction>,
    pub actions: &'a [ViewAction],
}

impl Pane {
    pub(super) fn header_card(&mut self, key: &str, card: HeaderCard<'_>, cx: &mut Context<Self>) -> Stateful<Div> {
        let open = card.open.cloned();
        let picture = card.backdrop.or(card.image);
        self.feature(picture, cx);
        let film = picture.and_then(|picture| self.skin_of(picture, cx));
        let body = match film {
            Some(skin) => theme::scoped(Scope::Film(skin), || self.card_body(key, &card, cx)).into_any_element(),
            None => self.card_body(key, &card, cx).into_any_element(),
        };
        let frame = div().id(look::id(key, "header")).w_full().child(body);
        self.clickable(frame, key, open.as_ref(), cx)
    }

    fn card_body(&mut self, key: &str, card: &HeaderCard<'_>, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let mut facts: Vec<&str> = card.subtitle.into_iter().collect();
        facts.extend(card.meta.iter().map(String::as_str));
        let marks = look::badges(card.badges).map(|row| row.mt(px(12.0)));
        let words = div()
            .min_w_0()
            .flex_1()
            .flex()
            .flex_col()
            .justify_center()
            .child(
                div()
                    .mb(px(8.0))
                    .text_size(px(15.0))
                    .font_weight(WEIGHT_650)
                    .text_color(p.accent)
                    .child(card.eyebrow.to_owned()),
            )
            .child(
                title(card.title.to_owned(), TitleSize::D2)
                    .max_width(px(720.0))
                    .lines(2)
                    .color(p.text_primary),
            )
            .children(facts_line(&facts).map(|line| line.mt(px(12.0))))
            .children(marks)
            .children(media::logos(key, card.logos, 24.0, 6, cx).map(|row| row.mt(px(12.0))))
            .children(card.text.map(|text| {
                div()
                    .mt(px(12.0))
                    .max_w(px(620.0))
                    .text_size(px(15.5))
                    .line_height(px(24.0))
                    .text_color(p.text_secondary)
                    .line_clamp(3)
                    .text_ellipsis()
                    .child(text.to_owned())
            }))
            .children(self.action_row(card.actions, key, cx).map(|row| row.mt(px(20.0))));
        let radius = theme::RADIUS_3XL;
        let poster = card.image.map(|image| {
            div()
                .flex_none()
                .w(px(170.0))
                .h(px(255.0))
                .rounded(px(14.0))
                .shadow(theme::elev_2())
                .child(
                    media::image_box(look::id(key, "poster"), image, size(px(170.0), px(255.0)), cx).rounded(px(14.0)),
                )
        });
        // Le décor sort de la carte par la droite ; à gauche, il s'enfonce dans son fond.
        let scene = card.backdrop.map(|backdrop| {
            let ground = |a: f32, at: f32| linear_color_stop(Rgba { a, ..p.surface_1 }, at);
            let corners = gpui::Corners {
                top_left: px(0.0),
                bottom_left: px(0.0),
                top_right: radius,
                bottom_right: radius,
            };
            div()
                .absolute()
                .top_0()
                .bottom_0()
                .right_0()
                .w(relative(0.58))
                .child(media::fill_box(look::id(key, "backdrop"), backdrop, cx).corners(corners))
                .child(div().absolute().inset_0().rounded_r(radius).bg(linear_gradient(
                    90.0,
                    ground(1.0, 0.0),
                    ground(0.24, 1.0),
                )))
        });
        div()
            .relative()
            .w_full()
            .overflow_hidden()
            .rounded(radius)
            .bg(p.surface_1)
            .text_color(p.text_primary)
            .children(scene)
            .child(
                div()
                    .relative()
                    .flex()
                    .gap(px(30.0))
                    .p(px(28.0))
                    .children(poster)
                    .child(words),
            )
    }

    /// L'en-tête COMPACT d'une feuille qui porte déjà le titre (`PersonSheet` de la référence) : la photo de
    /// 96 × 136 à gauche ; à droite le métier (14 demi-gras, marque), la méta (12, effacée), la bio (4 lignes).
    pub(super) fn header_compact(
        &mut self,
        key: &str,
        image: &ViewImage,
        subtitle: Option<&str>,
        meta: &[String],
        text: Option<&str>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let p = theme::palette();
        let photo = div()
            .flex_none()
            .w(px(96.0))
            .h(px(136.0))
            .rounded(theme::RADIUS_LG)
            .overflow_hidden()
            .child(
                media::image_box(look::id(key, "photo"), image, size(px(96.0), px(136.0)), cx)
                    .rounded(theme::RADIUS_LG),
            );
        let mut words = div().min_w_0().flex_1().flex().flex_col().gap(px(4.0));
        if let Some(subtitle) = subtitle {
            words = words.child(
                div()
                    .text_size(px(14.0))
                    .font_weight(theme::WEIGHT_SEMIBOLD)
                    .text_color(p.accent)
                    .child(subtitle.to_owned()),
            );
        }
        if let Some(line) = look::meta_line(meta) {
            words = words.child(div().text_size(px(12.0)).text_color(p.text_tertiary).child(line));
        }
        // La bio, repliée à 4 lignes avec son « Lire la suite » (le texte d'une vue : sa clé à lui).
        if let Some(text) = text {
            let bio = self.text_node(
                &format!("{key}.text"),
                text,
                ViewTextStyle::Body,
                ViewTone::Neutral,
                Some(4),
                cx,
            );
            words = words.child(bio.mt(px(4.0)));
        }
        div()
            .id(look::id(key, "header"))
            .w_full()
            .flex()
            .items_start()
            .gap(px(20.0))
            .child(photo)
            .child(words)
    }
}
