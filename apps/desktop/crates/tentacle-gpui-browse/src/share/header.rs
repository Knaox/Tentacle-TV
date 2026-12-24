//! LA TÊTE d'une liste partagée : la pastille de son auteur, son nom en très grand (« La liste de Malo »), le
//! bilan (« 5 titres · 4 films · 1 série · 1 hors du serveur ») et la promesse de lecture seule ; à droite, ce
//! qu'un membre en fait : tout ajouter à SA liste, ou retourner dans l'app.
use gpui::{Context, Div, div, prelude::*, px};
use tentacle_gpui_kit::components::{Button, ButtonVariant, TitleSize, title};
use tentacle_gpui_kit::theme::{self, WEIGHT_BOLD};
use tentacle_gpui_kit::{Icon, i18n, route, t};

use super::SharePage;

const AVATAR: f32 = 88.0;
const NARROW: f32 = 1000.0;

pub struct Counts {
    pub total: usize,
    pub movies: usize,
    pub series: usize,
    pub off_server: usize,
}

/// Le bilan, chaque part au pluriel juste ; une part à zéro se tait (le total jamais).
pub fn summary(counts: &Counts) -> String {
    let part = |key: &str, count: usize| i18n::tr_with(key, &[("count", count.to_string())]);
    let mut parts = vec![part("share:summaryTitles", counts.total)];
    if counts.movies > 0 {
        parts.push(part("share:summaryMovies", counts.movies));
    }
    if counts.series > 0 {
        parts.push(part("share:summarySeries", counts.series));
    }
    if counts.off_server > 0 {
        parts.push(part("share:summaryOffServer", counts.off_server));
    }
    parts.join(" · ")
}

/// Le partage ne transmet que le nom de son auteur : sa pastille porte son initiale.
fn avatar(owner: &str) -> Div {
    let letter: String = owner.trim().chars().take(1).flat_map(char::to_uppercase).collect();
    div()
        .size(px(AVATAR))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(theme::cta_brand_gradient())
        .font_family(theme::title_family(px(46.0)))
        .font_weight(WEIGHT_BOLD)
        .text_size(px(46.0))
        .line_height(px(AVATAR))
        .text_color(theme::action().ink)
        .child(letter)
}

fn words(owner: &str, likes: bool, counts: &Counts, width: f32) -> Div {
    let p = theme::palette();
    let name = [("name", owner.to_owned())];
    let heading = i18n::tr_with(
        if likes {
            "share:titleLikes"
        } else {
            "share:titleWatchlist"
        },
        &name,
    );
    div()
        .min_w_0()
        .flex_1()
        .child(
            title(heading, TitleSize::D1)
                .max_width(px(width * 0.55))
                .lines(if width < NARROW { 2 } else { 1 })
                .color(p.text_primary),
        )
        .child(
            div()
                .mt(px(8.0))
                .text_size(px(16.0))
                .line_height(px(24.0))
                .text_color(p.text_secondary)
                .child(summary(counts)),
        )
        .child(
            div()
                .max_w(px(620.0))
                .text_size(px(14.0))
                .line_height(px(22.0))
                .text_color(p.text_tertiary)
                .child(format!(
                    "{} {}",
                    i18n::tr_with("share:readOnlyNote", &name),
                    i18n::tr("share:liveNote")
                )),
        )
}

/// `selectable` : les titres du partage que ce serveur a ; aucun, rien à ajouter.
pub fn header(
    page: &SharePage,
    owner: &str,
    likes: bool,
    counts: &Counts,
    selectable: Vec<String>,
    width: f32,
    cx: &mut Context<SharePage>,
) -> Div {
    let add_all = (!selectable.is_empty()).then(|| {
        let label = match (page.adding, likes) {
            (true, _) => t!("share:adding"),
            (false, true) => t!("mue:library.addAllLikes"),
            (false, false) => t!("mue:library.addAll"),
        };
        Button::new("share-add-all", label)
            .variant(ButtonVariant::Play)
            .icon(Icon::PlusBold)
            .disabled(page.adding)
            .on_click(cx.listener(move |page, _, _, cx| {
                page.selected = selectable.iter().cloned().collect();
                page.add(likes, cx);
            }))
    });
    let gestures = div()
        .flex()
        .flex_none()
        // Une page étroite les empile : le nom garde sa place.
        .when(width < NARROW, |gestures| gestures.flex_col().items_end())
        .gap(px(10.0))
        .child(Button::new("share-open-app", t!("share:openApp")).on_click(|_, _, cx| route::navigate("/", cx)))
        .children(add_all);
    let author = div()
        .min_w_0()
        .flex_1()
        .flex()
        .items_center()
        .gap(px(20.0))
        .child(avatar(owner))
        .child(words(owner, likes, counts, width));
    div()
        .mb(px(34.0))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(20.0))
        .child(author)
        .child(gestures)
}
