//! L'EN-TÊTE d'un titre ou d'une page (`header`) : avec un fond (`backdrop`), une BANNIÈRE — l'image,
//! le voile qui l'assombrit par le bas, l'affiche, le titre et ses faits posés dessus, en blanc
//! constant (c'est l'image qui commande le contraste) ; sans fond, l'affiche et les mots sur la page.
use gpui::{Context, Div, Stateful, div, linear_color_stop, linear_gradient, prelude::*, px, relative, size};
use tentacle_client::ViewNode;
use tentacle_gpui_kit::theme::{self, FONT_DISPLAY, WEIGHT_EXTRABOLD, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};

use super::header_card::HeaderCard;

use crate::pane::Pane;
use crate::{look, media};

const BANNER_HEIGHT: f32 = 380.0;
/// La bannière d'une feuille plein cadre : plus haute, ses coins du HAUT à ceux de la feuille.
const HERO_HEIGHT: f32 = 460.0;

/// Le rayon de la feuille du kit (`components::sheet`) : 28 sous le verre, 24 sans (M-16 : GPUI ne découpe
/// qu'en rectangle, une bannière sans coins débordait de la feuille arrondie).
fn sheet_radius() -> gpui::Pixels {
    if tentacle_gpui_kit::glass::enabled() {
        px(28.0)
    } else {
        theme::RADIUS_3XL
    }
}
/// Le fond de l'en-tête de cinéma sous son image (`--vg-hero-bg` : #0C0C12), le même dans les deux thèmes.
const HERO_GROUND: gpui::Rgba = gpui::Rgba {
    r: 12.0 / 255.0,
    g: 12.0 / 255.0,
    b: 18.0 / 255.0,
    a: 1.0,
};

impl Pane {
    pub(super) fn header_node(&mut self, key: &str, node: &ViewNode, cx: &mut Context<Self>) -> Stateful<Div> {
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
            title,
            subtitle,
            image,
            backdrop,
            meta,
            text,
            badges,
            logos,
            open,
            actions,
            ..
        } = node
        else {
            return div().id(look::id(key, "header"));
        };
        let p = theme::palette();
        let on_media = backdrop.is_some();
        // En tête d'une feuille plein cadre : la bannière touche ses bords et se fond dans son fond.
        let hero = self.ui.hero && key == "n.0" && on_media;
        let (banner_height, banner_radius) = if hero {
            (HERO_HEIGHT, sheet_radius())
        } else {
            (BANNER_HEIGHT, theme::RADIUS_2XL)
        };
        // Plein cadre : l'image peinte arrondie et PROLONGÉE d'un rayon sous le bord bas, que le cadre coupe —
        // seuls ses coins du haut se voient ; le bas reste droit, fondu dans le sol de l'en-tête.
        let (bleed, bottom_radius) = if hero {
            (banner_radius, px(0.0))
        } else {
            (px(0.0), banner_radius)
        };
        // Un surtitre dans une PAGE (le meilleur résultat d'une recherche) : la carte de la référence.
        if let (false, Some(eyebrow)) = (hero, eyebrow.as_deref()) {
            let card = HeaderCard {
                eyebrow,
                title,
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
        let (ink, soft) = if on_media {
            (p.on_media_primary, p.on_media_secondary)
        } else {
            (p.text_primary, p.text_secondary)
        };
        let mut words = div().min_w_0().flex_1().flex().flex_col().gap(px(8.0));
        if let Some(eyebrow) = eyebrow {
            // La méta en SURTITRE (`text-xs font-semibold uppercase tracking-[0.12em]`) : « FILM · 1999 · 2H 16MIN ».
            words = words.child(
                div()
                    .text_size(px(12.0))
                    .line_height(px(16.0))
                    .font_weight(WEIGHT_SEMIBOLD)
                    .text_color(soft)
                    .child(look::tracked(&eyebrow.to_uppercase(), 12.0, 1.4)),
            );
        }
        words = words.child(
            div()
                .font_family(FONT_DISPLAY)
                .text_size(px(if hero { 44.0 } else { 36.0 }))
                .line_height(px(if hero { 50.0 } else { 42.0 }))
                .font_weight(WEIGHT_EXTRABOLD)
                .text_color(ink)
                .child(title.clone()),
        );
        if let Some(subtitle) = subtitle {
            words = words.child(div().text_size(px(16.0)).text_color(soft).child(subtitle.clone()));
        }
        if let Some(line) = look::meta_row(meta) {
            words = words.child(
                div()
                    .text_size(px(14.0))
                    .font_weight(WEIGHT_MEDIUM)
                    .text_color(soft)
                    .child(line),
            );
        }
        let mut marks = div().flex().flex_wrap().items_center().gap(px(10.0));
        let mut marked = false;
        // Sur l'en-tête sombre d'une fiche : les pastilles « media » (les mêmes dans les deux thèmes).
        if hero && !badges.is_empty() {
            marks = marks.children(badges.iter().map(look::badge_on_media));
            marked = true;
        } else if let Some(row) = look::badges(badges) {
            marks = marks.child(row);
            marked = true;
        }
        if let Some(row) = media::logos(key, logos, 24.0, 6, cx) {
            marks = marks.child(row);
            marked = true;
        }
        // Dans une fiche (la bannière d'une feuille), les pastilles et les gestes vont SOUS l'image, sur la
        // feuille (`TitleHeader` de la référence) ; ailleurs, avec les mots.
        // L'en-tête de cinéma reste SOMBRE dans les deux thèmes, jusqu'au corps (`--vg-hero-bg` de la référence).
        let mut below = div()
            .w_full()
            .px(px(28.0))
            .pt(px(20.0))
            .pb(px(24.0))
            .bg(HERO_GROUND)
            .flex()
            .flex_col()
            .gap(px(16.0));
        if marked && hero {
            below = below.child(marks);
        } else if marked {
            words = words.child(marks);
        }
        if let Some(text) = text {
            words = words.child(
                div()
                    .max_w(px(720.0))
                    .text_size(px(15.0))
                    .line_height(px(23.0))
                    .text_color(soft)
                    .line_clamp(4)
                    .text_ellipsis()
                    .child(text.clone()),
            );
        }
        if hero {
            if let Some(row) = self.action_row_on_media(actions, key, cx) {
                below = below.child(row);
            }
        } else if let Some(row) = self.action_row(actions, key, cx) {
            words = words.child(row.mt(px(8.0)));
        }
        let poster = image.as_ref().map(|image| {
            let (width, height) = match (hero, on_media) {
                (true, _) => (172.0, 258.0),
                (_, true) => (140.0, 210.0),
                _ => (180.0, 270.0),
            };
            div()
                .flex_none()
                .w(px(width))
                .h(px(height))
                .rounded(theme::RADIUS_LG)
                .overflow_hidden()
                .shadow(theme::elev_2())
                .child(
                    media::image_box(look::id(key, "poster"), image, size(px(width), px(height)), cx)
                        .rounded(theme::RADIUS_LG),
                )
        });
        let content = div()
            .w_full()
            .flex()
            .items_end()
            .gap(px(24.0))
            .children(poster)
            .child(words);
        let frame = div().id(look::id(key, "header")).w_full();
        let frame = match backdrop {
            Some(backdrop) => {
                let stop = |alpha: f32, at: f32| linear_color_stop(theme::scrim_media(alpha), at);
                frame
                    .relative()
                    .h(px(banner_height))
                    .rounded_t(banner_radius)
                    .rounded_b(bottom_radius)
                    .overflow_hidden()
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .right_0()
                            .h(px(banner_height) + bleed)
                            .child(media::fill_box(look::id(key, "backdrop"), backdrop, cx).rounded(banner_radius)),
                    )
                    // Le voile : rien en haut, presque noir en bas (deux calques : GPUI ne sait que deux arrêts).
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .right_0()
                            .h(relative(0.4))
                            .rounded_t(banner_radius)
                            .bg(linear_gradient(180.0, stop(0.05, 0.0), stop(0.3, 1.0))),
                    )
                    .child(
                        div()
                            .absolute()
                            .bottom_0()
                            .left_0()
                            .right_0()
                            .h(relative(0.6))
                            .rounded_b(bottom_radius)
                            .bg(linear_gradient(180.0, stop(0.3, 0.0), stop(0.92, 1.0))),
                    )
                    .child(
                        div()
                            .absolute()
                            .left_0()
                            .right_0()
                            .bottom_0()
                            .p(px(28.0))
                            .child(content),
                    )
            }
            None => frame.child(content),
        };
        let frame = if hero {
            div()
                .id(look::id(key, "hero"))
                .w_full()
                .flex()
                .flex_col()
                .child(frame)
                .child(below)
        } else {
            frame
        };
        self.clickable(frame, key, open.as_deref(), cx)
    }
}
