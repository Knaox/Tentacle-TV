//! « Du neuf » (`/whats-new`) : la dernière version qui a quelque chose à montrer, son titre à l'affiche, une
//! carte par nouveauté (`card.rs`) ; puis les versions passées, repliées, à relire une par une. La liste vient du
//! registre, pas de la version de l'app : une version écrite d'avance s'y lit déjà.
use std::collections::BTreeSet;

use gpui::{
    AnyElement, AppContext, Context, IntoElement, ParentElement, Render, ScrollHandle, Styled, Window, div, prelude::*,
    px, relative,
};
use tentacle_client::{WhatsNewFeature, WhatsNewSelection};
use tentacle_gpui_kit::components::{TitleSize, Tone, modal, tag, title};
use tentacle_gpui_kit::{comeback, page, session, t, theme};

use super::card::rows;
use super::releases::{Audience, RELEASES, poster, shown};
use super::view::WhatsNewView;

pub(super) const GAP: f32 = 14.0;
/// La marge d'une carte, de chaque côté de sa scène.
pub(super) const INNER: f32 = 22.0;

/// Sous cette largeur, une seule colonne.
const NARROW: f32 = 760.0;

pub struct NewsPage {
    pub(super) scenes: super::scene::SceneHost,
    /// La carte sous le pointeur : sa scène joue en boucle.
    pub(super) hovered: Option<usize>,
    /// Les cartes déjà vues : leur scène a joué, ou joue.
    pub(super) seen: BTreeSet<usize>,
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

impl NewsPage {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            scenes: super::scene::SceneHost::new(cx),
            hovered: None,
            seen: BTreeSet::new(),
            open: BTreeSet::new(),
            scroll: page::scroll(cx),
        }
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
        let latest = versions.first().map(|(version, _)| *version).unwrap_or_default();
        let (headline, lead) = poster(latest);
        let mut cards: Vec<AnyElement> = Vec::new();
        if let Some((version, features)) = versions.first() {
            for (row, shape) in rows(features.len(), width < NARROW) {
                let each = (width - GAP * (row.len() - 1) as f32) / row.len() as f32;
                let row = row
                    .into_iter()
                    .map(|index| self.card(version, features, index, (each, shape), window, cx));
                cards.push(
                    div()
                        .flex()
                        .gap(px(GAP))
                        .children(row.collect::<Vec<_>>())
                        .into_any_element(),
                );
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
                        div()
                            .mb(px(14.0))
                            .flex()
                            .child(tag(t!("mueSettings:news.version", version = latest), Tone::Key)),
                    )
                    // Une ligne d'un bord à l'autre, comme une affiche.
                    .child(
                        title(headline, TitleSize::D0)
                            .max_width(px(width))
                            .lines(if width < NARROW { 2 } else { 1 })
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
                            .child(lead),
                    )
                    .child(div().w(px(width)).flex().flex_col().gap(px(GAP)).children(cards))
                    .when(!past.is_empty(), |page| {
                        let heading = title(t!("mueSettings:news.before"), TitleSize::D3).color(p.text_primary);
                        page.child(div().mt(px(46.0)).mb(px(4.0)).child(heading))
                    })
                    .child(div().w(px(width)).children(past)),
            )
    }
}
