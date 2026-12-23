//! « Du neuf » (`/whats-new`) : la dernière version qui a quelque chose à montrer, une carte par nouveauté
//! — sa scène au repos, jouée sous le pointeur, en grand au toucher (`view.rs`) — puis les versions
//! passées, repliées, à relire une par une.
use std::collections::BTreeSet;

use gpui::{
    AnyElement, AppContext, Context, IntoElement, ParentElement, Render, ScrollHandle, SharedString, Styled, Window,
    div, prelude::*, px, relative,
};
use tentacle_client::{WhatsNewFeature, WhatsNewSelection};
use tentacle_gpui_kit::components::{TitleSize, modal, panel, title};
use tentacle_gpui_kit::{bench, comeback, page, session, t, theme};

use super::releases::{Audience, RELEASES, shown};
use super::view::{WhatsNewView, tr};

pub(super) const GAP: f32 = 14.0;
/// La marge d'une carte, de chaque côté de sa scène.
pub(super) const INNER: f32 = 22.0;

pub struct NewsPage {
    scenes: super::scene::SceneHost,
    /// La carte sous le pointeur : sa scène joue.
    hovered: Option<usize>,
    /// Les versions passées dépliées.
    pub(super) open: BTreeSet<&'static str>,
    scroll: ScrollHandle,
}

/// La fonction du moteur qui répond d'une capacité du serveur ; celles d'une même version vont ensemble.
fn feature_behind(capability: &str) -> &'static str {
    match capability {
        "music.library" => "octave.library",
        "trailers.preview" => "discovery.trailerPreview",
        // Toutes de la 1.30.0 : le serveur qui sait l'une sait les autres.
        _ => "library.heroRecoKinds",
    }
}

fn versions(cx: &gpui::App) -> Vec<(&'static str, Vec<WhatsNewFeature>)> {
    let known = session::features(cx).map(|view| view.features).unwrap_or_default();
    let capable = |capability: &str| {
        let key = feature_behind(capability);
        known.iter().any(|feature| feature.key == key && feature.available)
    };
    let mut traits = Vec::new();
    if tentacle_gpui_kit::glass::enabled() {
        traits.extend(["liquidGlass", "liquidGlassPlayer"]);
    }
    if cfg!(feature = "jellyfin-direct") {
        traits.push("jellyfinDirect");
    }
    let audience = Audience {
        is_admin: session::view(cx).is_some_and(|view| view.is_admin),
        capable: &capable,
        traits: &traits,
    };
    let told = RELEASES
        .iter()
        .map(|release| (release.version, shown(release, &audience)));
    told.filter(|(_, features)| !features.is_empty()).collect()
}

/// La feuille d'une version, ouverte sur la nouveauté `index`.
pub(super) fn open(version: &'static str, features: Vec<WhatsNewFeature>, index: usize, cx: &mut gpui::App) {
    let selection = WhatsNewSelection {
        features,
        from: None,
        to: Some(version),
        spans_releases: false,
    };
    modal::open(cx, 980.0, move |window, cx| {
        cx.new(|cx| WhatsNewView::new(selection, index, window, cx)).into()
    });
}

/// Les deux largeurs d'une rangée de cartes (`.two` : 1,6 pour 1) ; une seule colonne sous 760. PUR.
fn columns(width: f32) -> (f32, f32) {
    if width < 760.0 {
        return (width, width);
    }
    let wide = ((width - GAP) * 1.6 / 2.6).round();
    (wide, width - GAP - wide)
}

/// La carte `index` est-elle la large de sa rangée ? Une rangée sur deux s'inverse. PUR.
fn is_wide(index: usize) -> bool {
    matches!(index % 4, 0 | 3)
}

impl NewsPage {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            scenes: super::scene::SceneHost::new(window, cx, |view: &mut Self| &mut view.scenes),
            hovered: None,
            open: BTreeSet::new(),
            scroll: page::scroll(cx),
        }
    }

    fn card(
        &mut self,
        version: &'static str,
        features: &[WhatsNewFeature],
        index: usize,
        (width, height): (f32, f32),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = theme::palette();
        let feature = &features[index];
        let room = width - INNER * 2.0;
        // La scène remplit sa case ; dans une carte large, le haut et le bas en débordent, à parts égales.
        let full = room * 9.0 / 16.0;
        let height = height.min(full);
        let scene = if self.hovered == Some(index) {
            self.scenes.playing(feature.scene, room, window, cx)
        } else {
            self.scenes.still(feature.scene, room)
        };
        let all = features.to_vec();
        panel()
            .id(SharedString::from(format!("news-card-{index}")))
            .relative()
            .children(bench::probe(format!("news.card.{index}")))
            .tab_index(0)
            .w(px(width))
            .flex_none()
            .p(px(INNER))
            .cursor_pointer()
            .hover(move |style| style.bg(p.surface_2))
            .on_hover(cx.listener(move |view, over: &bool, _, cx| {
                if *over {
                    view.hovered = Some(index);
                    view.scenes.restart();
                } else if view.hovered == Some(index) {
                    view.hovered = None;
                }
                cx.notify();
            }))
            .child(
                div()
                    .relative()
                    .w(px(room))
                    .h(px(height))
                    .overflow_hidden()
                    .rounded(px(14.0))
                    .child(div().absolute().left_0().top(px((height - full) / 2.0)).child(scene)),
            )
            .child(
                div().mt(px(20.0)).mb(px(6.0)).child(
                    title(tr(&feature.title_key), TitleSize::D2)
                        .points(px(36.0))
                        .max_width(px(room))
                        .lines(2)
                        .color(p.text_primary),
                ),
            )
            .child(
                div()
                    .text_size(px(15.0))
                    .line_height(px(23.0))
                    .text_color(p.text_secondary)
                    .child(tr(&feature.body_key)),
            )
            .on_click(move |_, _, cx| open(version, all.clone(), index, cx))
            .into_any_element()
    }
}

impl Render for NewsPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        comeback::name(t!("mueSettings:news.title"), cx);
        // Les couleurs de l'utilisateur à pleine voix, comme la maquette.
        theme::film::own_theme(cx);
        let p = theme::palette();
        let width = f32::from(page::width(window) - page::PAD_LEFT - page::PAD_RIGHT).min(1240.0);
        let versions = versions(cx);
        let (wide, narrow) = columns(width);
        let mut cards: Vec<AnyElement> = Vec::new();
        if let Some((version, features)) = versions.first() {
            for index in 0..features.len() {
                // La dernière d'un compte impair prend toute la rangée.
                let alone = index + 1 == features.len() && index % 2 == 0;
                let width = match (alone, is_wide(index)) {
                    (true, _) => width,
                    (_, true) => wide,
                    _ => narrow,
                };
                // Les deux scènes d'une rangée ont la même hauteur, celle de la plus étroite.
                let height = if alone {
                    (width - INNER * 2.0) * 0.36
                } else {
                    (narrow - INNER * 2.0) * 9.0 / 16.0
                };
                cards.push(self.card(version, features, index, (width, height), window, cx));
            }
        }
        let past: Vec<AnyElement> = versions
            .iter()
            .skip(1)
            .map(|(version, features)| self.past(version, features, cx))
            .collect();
        div()
            .id("news-page")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .child(
                div()
                    .pt(page::TOP)
                    .pb(px(110.0))
                    .pl(page::PAD_LEFT)
                    .pr(page::PAD_RIGHT)
                    .child(
                        title(t!("mueSettings:news.title"), TitleSize::D0)
                            .max_width(px(width))
                            .color(p.text_primary),
                    )
                    .child(
                        div()
                            .mt(px(12.0))
                            .mb(px(34.0))
                            .max_w(relative(1.0))
                            .text_size(px(17.0))
                            .line_height(px(26.0))
                            .text_color(p.text_secondary)
                            .child(t!("mueSettings:news.lead")),
                    )
                    .child(div().w(px(width)).flex().flex_wrap().gap(px(GAP)).children(cards))
                    .child(div().w(px(width)).mt(px(GAP)).children(past)),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_fills_the_page_and_the_wide_card_changes_side() {
        let (wide, narrow) = columns(1140.0);
        assert_eq!(wide + narrow + GAP, 1140.0);
        assert!(wide > narrow);
        assert_eq!(columns(700.0), (700.0, 700.0));
        assert_eq!([0, 1, 2, 3, 4].map(is_wide), [true, false, false, true, true]);
    }
}
