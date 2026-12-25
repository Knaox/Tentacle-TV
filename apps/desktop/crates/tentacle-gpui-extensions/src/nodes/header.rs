//! L'EN-TÊTE d'un titre ou d'une page (`header`). Avec un fond (`backdrop`), l'image fait la scène : dans une fiche
//! (l'en-tête d'une feuille) elle touche ses bords, le titre géant et les gestes posés dessus ; ailleurs, une bannière.
//! Sans fond, l'affiche et les mots sur la page. En tête d'une PAGE, c'est `scene.rs` qui le dessine.
use gpui::{AnyElement, Context, Div, Stateful, Window, div, prelude::*, px, size};
use tentacle_client::ViewNode;
use tentacle_gpui_kit::cards::clip::CardClip;
use tentacle_gpui_kit::components::{TitleSize, title};
use tentacle_gpui_kit::images::Placeholder;
use tentacle_gpui_kit::motion;
use tentacle_gpui_kit::theme::{self, Scope};
use tentacle_gpui_kit::title_logo::film_title;

use super::header_card::HeaderCard;
use super::scene::facts_line;
use crate::pane::Pane;
use crate::pane::landing::ARRIVAL;
use crate::pane::seeded::hero_size;
use crate::{look, media};

const BANNER_HEIGHT: f32 = 400.0;
const HERO_PAD: f32 = 36.0;
/// L'affiche d'une fiche.
pub(crate) const POSTER: (f32, f32) = (176.0, 264.0);

/// Le rayon de la feuille du kit (`components::sheet`), avec et sans verre. GPUI ne découpe qu'en rectangle : ce qui
/// touche les bords de la feuille porte ses coins (la bannière en haut, le fond de la feuille en bas).
pub(crate) const SHEET_RADIUS: gpui::Pixels = px(26.0);

impl Pane {
    pub(super) fn header_node(
        &mut self,
        key: &str,
        node: &ViewNode,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        // L'en-tête d'ADMINISTRATION (`icon`, sans image ni fond : additif du 29/11) — la carte de CEF.
        if let ViewNode::Header {
            title,
            subtitle,
            icon: Some(glyph),
            image: None,
            backdrop: None,
            badges,
            ..
        } = node
        {
            return self.admin_header(key, title, subtitle.as_deref(), glyph, badges);
        }
        // Dans une FEUILLE, l'en-tête sans fond qui redit le titre de la feuille (une personne) : compact, le
        // nom n'est pas redit (`PersonSheet` : la photo, le métier en marque, le lieu, la bio).
        if let ViewNode::Header {
            title,
            subtitle,
            image: Some(image),
            backdrop: None,
            meta,
            text,
            ..
        } = node
            && self.kind == crate::pane::PaneKind::Sheet
            && self.doc.as_ref().is_some_and(|doc| doc.title == *title)
        {
            return self.header_compact(key, image, subtitle.as_deref(), meta, text.as_deref(), cx);
        }
        let ViewNode::Header {
            eyebrow,
            title: name,
            subtitle,
            image,
            backdrop,
            meta,
            text,
            badges,
            logos,
            open,
            actions,
            logo,
            journey,
            ..
        } = node
        else {
            return div().id(look::id(key, "header"));
        };
        // Un surtitre dans une PAGE (le meilleur résultat d'une recherche) : la carte.
        let hero = self.ui.hero && key == "n.0" && backdrop.is_some();
        if let (false, Some(eyebrow)) = (hero, eyebrow.as_deref()) {
            let card = HeaderCard {
                eyebrow,
                title: name,
                subtitle: subtitle.as_deref(),
                image: image.as_ref(),
                backdrop: backdrop.as_ref(),
                meta,
                text: text.as_deref(),
                badges,
                logos,
                open: open.as_deref(),
                actions,
            };
            return self.header_card(key, card, cx);
        }
        let on_media = backdrop.is_some();
        let mut facts: Vec<&str> = Vec::new();
        facts.extend(eyebrow.as_deref());
        facts.extend(subtitle.as_deref());
        facts.extend(meta.iter().map(String::as_str));
        let build = |pane: &mut Self, window: &mut Window, cx: &mut Context<Self>| -> AnyElement {
            let p = theme::palette();
            let mut words = div().min_w_0().flex_1().flex().flex_col();
            if !badges.is_empty() {
                let marks = badges.iter().map(|badge| {
                    if on_media {
                        look::badge_on_media(badge)
                    } else {
                        look::badge(badge)
                    }
                });
                words = words.child(div().mb(px(12.0)).flex().flex_wrap().gap(px(8.0)).children(marks));
            }
            let points = theme::title(TitleSize::D1, window).size * if hero { 0.86 } else { 0.7 };
            let room = px(if hero { 700.0 } else { 620.0 });
            let written = title(name.clone(), TitleSize::D1)
                .points(points)
                .max_width(room)
                .lines(2)
                .color(p.text_primary);
            let logo = logo.as_ref().and_then(|logo| media::shown_url(logo, cx));
            let titled = film_title("ext-header", name.clone(), logo.as_deref(), written)
                .like(TitleSize::D1)
                .points(points)
                .room(room);
            let sown = hero && pane.ui.sown;
            // Ce qui prend la place d'une attente vient en fondu.
            let arrived = sown && !pane.is_seeded();
            let arriving = |id: &str, row: Div| {
                if arrived {
                    motion::fade_in(look::id(key, id), row, ARRIVAL).into_any_element()
                } else {
                    row.into_any_element()
                }
            };
            let mut below = div()
                .children(facts_line(&facts).map(|line| line.mt(px(14.0))))
                .children(media::logos(key, logos, 26.0, 6, cx).map(|row| arriving("logos", row.mt(px(12.0)))));
            if let Some(text) = text {
                below = below.child(
                    div()
                        .mt(px(12.0))
                        .max_w(px(640.0))
                        .text_size(px(15.5))
                        .line_height(px(24.0))
                        .text_color(p.text_secondary)
                        .line_clamp(3)
                        .text_ellipsis()
                        .child(text.clone()),
                );
            }
            below = below.children(journey.as_ref().map(|journey| {
                div()
                    .mt(px(18.0))
                    .max_w(px(560.0))
                    .child(super::journey::ribbon(journey, true))
            }));
            // Ouverte avant sa vue, la fiche garde sous son titre la place qu'elle s'est donnée : ses gestes au pied, ce
            // qui manque au-dessus d'eux. Le titre ne monte ni ne descend.
            below = below.flex().flex_col();
            if sown {
                below = below.min_h(pane.ui.under_title).child(div().flex_1());
            }
            let gestures = if hero && pane.is_seeded() {
                pane.failed.is_none().then(crate::waiting::gestures)
            } else if on_media {
                pane.action_row_on_media(actions, key, cx)
            } else {
                pane.action_row(actions, key, cx)
            };
            below = below.children(gestures.map(|row| arriving("acts", row.mt(px(20.0)))));
            words = words.child(titled).child(below);
            let poster = image.as_ref().map(|image| {
                let (width, height) = if hero { POSTER } else { (150.0, 225.0) };
                let shown = size(px(width), px(height));
                let faces = if hero {
                    pane.hero_poster(key, image, shown, cx)
                } else {
                    vec![media::image_box(look::id(key, "poster"), image, shown, cx)]
                };
                let faces = faces.into_iter().map(|face| face.rounded(px(14.0)));
                div()
                    .relative()
                    .flex_none()
                    .w(px(width))
                    .h(px(height))
                    .rounded(px(14.0))
                    .shadow(theme::elev_2())
                    .children(faces.map(|face| div().absolute().inset_0().child(face)))
            });
            let content = div()
                .w_full()
                .flex()
                .items_end()
                .gap(px(28.0))
                .children(poster)
                .child(words);
            let Some(backdrop) = backdrop else {
                return content.into_any_element();
            };
            pane.header_scene(key, backdrop, content, hero, window, cx)
                .into_any_element()
        };
        // Sur une image, l'en-tête est sombre dans les deux thèmes.
        let film = if hero {
            backdrop.as_ref().and_then(|image| self.hero_skin(image, cx))
        } else {
            None
        };
        let inner = if let Some(skin) = film {
            // En tête d'une fiche : la nuit du film, pas celle du thème — l'image se fond dans la feuille.
            let night = || theme::scoped(Scope::Film(skin), || build(self, window, cx));
            theme::scoped(Scope::Dark, night).into_any_element()
        } else if on_media {
            theme::scoped(Scope::Dark, || build(self, window, cx)).into_any_element()
        } else {
            build(self, window, cx)
        };
        let frame = div().id(look::id(key, "header")).w_full().child(inner);
        self.clickable(frame, key, open.as_deref(), cx)
    }

    /// L'image, son voile et ce qui s'y pose. Plein cadre (`hero`), elle porte les coins du haut de sa feuille et se
    /// fond dans son fond ; ailleurs, les siens.
    fn header_scene(
        &mut self,
        key: &str,
        backdrop: &tentacle_client::ViewImage,
        content: Div,
        hero: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let p = theme::palette();
        let (height, pad) = if hero {
            (hero_size(window, cx).height, HERO_PAD)
        } else {
            (px(BANNER_HEIGHT), 28.0)
        };
        let frame = div()
            .relative()
            .w_full()
            .h(height)
            .overflow_hidden()
            .text_color(p.text_primary);
        let content = div().absolute().left_0().right_0().bottom_0().p(px(pad)).child(content);
        if hero {
            let radius = SHEET_RADIUS;
            let corners = gpui::Corners {
                top_left: radius,
                top_right: radius,
                bottom_right: px(0.0),
                bottom_left: px(0.0),
            };
            // Ouverte avant sa vue : l'image de la carte dessous, la grande vient par-dessus quand elle est décodée.
            let under = self.under(key, backdrop, corners, window, cx);
            let picture = (!self.is_seeded()).then(|| {
                let shown = hero_size(window, cx);
                let picture = media::image_box(look::id(key, "backdrop"), backdrop, shown, cx).corners(corners);
                let bare = under.is_some();
                div().absolute().inset_0().child(if bare {
                    picture.placeholder(Placeholder::None)
                } else {
                    picture
                })
            });
            return frame
                .rounded_t(radius)
                .children(under)
                .children(picture)
                .children(super::header_veil::sheet_veil(radius))
                .child(content);
        }
        let picture = media::fill_box(look::id(key, "backdrop"), backdrop, cx);
        let clip = CardClip::new(theme::RADIUS_3XL);
        frame
            .rounded(clip.radius())
            .child(div().absolute().inset_0().child(picture.rounded(clip.radius())))
            .children(super::scene::foot_veil(clip))
            .child(content)
    }
}
