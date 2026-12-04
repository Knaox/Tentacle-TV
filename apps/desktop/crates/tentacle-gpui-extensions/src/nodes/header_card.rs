//! L'en-tête en CARTE : un en-tête avec surtitre posé DANS une page (le meilleur résultat d'une
//! recherche — `TopResult.tsx` de la référence) : `rounded-3xl bg-surface-1` cerclé, le fond du titre à
//! 40 % fondu vers la gauche, l'affiche de 128 × 192, puis le surtitre de marque en capitales espacées,
//! le titre, sa méta, ses pastilles, deux lignes de résumé et les gestes.
use gpui::{Context, Div, Rgba, Stateful, div, linear_color_stop, linear_gradient, prelude::*, px, size};
use tentacle_client::{ViewAction, ViewBadge, ViewImage, ViewLogo, ViewTextStyle, ViewTone};
use tentacle_gpui_kit::theme::{self, WEIGHT_BOLD};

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
        let p = theme::palette();
        let mut words = div()
            .min_w_0()
            .flex_1()
            .flex()
            .flex_col()
            .justify_center()
            // `text-[11px] font-bold uppercase tracking-[0.12em] text-brand-light`.
            .child(
                div()
                    .text_size(px(11.0))
                    .line_height(px(16.0))
                    .font_weight(WEIGHT_BOLD)
                    .text_color(p.brand_light)
                    .child(look::tracked(&card.eyebrow.to_uppercase(), 11.0, 1.3)),
            )
            // `mt-1 line-clamp-2 text-3xl font-bold leading-tight`.
            .child(
                div()
                    .mt(px(4.0))
                    .text_size(px(30.0))
                    .line_height(px(36.0))
                    .font_weight(WEIGHT_BOLD)
                    .text_color(p.text_primary)
                    .line_clamp(2)
                    .text_ellipsis()
                    .child(card.title.to_owned()),
            );
        let meta: Vec<String> = card
            .subtitle
            .map(str::to_owned)
            .into_iter()
            .chain(card.meta.iter().cloned())
            .collect();
        if let Some(line) = look::meta_row(&meta) {
            words = words.child(
                div()
                    .mt(px(4.0))
                    .text_size(px(14.0))
                    .text_color(p.text_secondary)
                    .child(line),
            );
        }
        let mut marks = div().mt(px(8.0)).flex().flex_wrap().items_center().gap(px(8.0));
        let mut marked = false;
        if let Some(row) = look::badges(card.badges) {
            marks = marks.child(row);
            marked = true;
        }
        if let Some(row) = media::logos(key, card.logos, 22.0, 6, cx) {
            marks = marks.child(row);
            marked = true;
        }
        if marked {
            words = words.child(marks);
        }
        if let Some(text) = card.text {
            words = words.child(
                div()
                    .mt(px(8.0))
                    .max_w(px(960.0))
                    .text_size(px(14.0))
                    .line_height(px(23.0))
                    .text_color(p.text_tertiary)
                    .line_clamp(2)
                    .text_ellipsis()
                    .child(text.to_owned()),
            );
        }
        if let Some(row) = self.action_row(card.actions, key, cx) {
            words = words.child(row.mt(px(12.0)));
        }
        let poster = card.image.map(|image| {
            div()
                .flex_none()
                .w(px(128.0))
                .h(px(192.0))
                .rounded(theme::RADIUS_LG)
                .overflow_hidden()
                .shadow(theme::elev_2())
                .child(
                    media::image_box(look::id(key, "poster"), image, size(px(128.0), px(192.0)), cx)
                        .rounded(theme::RADIUS_LG),
                )
        });
        let radius = theme::RADIUS_3XL;
        let backdrop = card.backdrop.map(|backdrop| {
            div()
                .absolute()
                .inset_0()
                .opacity(0.4)
                .child(media::fill_box(look::id(key, "backdrop"), backdrop, cx).rounded(radius))
        });
        // `linear-gradient(90deg, surface-1 0%, scrim 35 % à 60 %, transparent)` : deux arrêts, la surface à gauche.
        let clear = Rgba { a: 0.0, ..p.surface_1 };
        let veil = div().absolute().inset_0().rounded(radius).bg(linear_gradient(
            90.0,
            linear_color_stop(p.surface_1, 0.0),
            linear_color_stop(clear, 1.0),
        ));
        let frame = div()
            .id(look::id(key, "header"))
            .relative()
            .w_full()
            .overflow_hidden()
            .rounded(radius)
            .bg(p.surface_1)
            .border_1()
            .border_color(p.border_subtle)
            .children(backdrop)
            .child(veil)
            .child(
                div()
                    .relative()
                    .flex()
                    .gap(px(24.0))
                    .p(px(24.0))
                    .children(poster)
                    .child(words),
            );
        self.clickable(frame, key, card.open, cx)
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
                    .text_color(p.brand_light)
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
