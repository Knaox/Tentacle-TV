//! Les nœuds SIMPLES : texte, section, colonnes, avis, séparation.
use gpui::{Context, Div, Window, div, prelude::*, px};
use tentacle_client::{ViewAction, ViewAlign, ViewNode, ViewTabsStyle, ViewTextStyle, ViewTone};
use tentacle_gpui_kit::components::ButtonSize;
use tentacle_gpui_kit::theme::{
    self, FONT_DISPLAY, FONT_TEXT, WEIGHT_BOLD, WEIGHT_EXTRABOLD, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD,
};
use tentacle_gpui_kit::{Icon, icon, t};

use crate::look;
use crate::pane::Pane;
use crate::parts::paragraphs;

/// Au-delà de ce nombre de signes par ligne repliée, un texte a (sans doute) une suite à lire.
const CLAMP_CHARS_PER_LINE: usize = 90;

pub(super) fn divider() -> Div {
    div().w_full().h(px(1.0)).bg(theme::palette().border_subtle)
}

/// Une NOTE sous des lignes de corps : 13 pt, encre tertiaire (sauf ton dit), détachée de 4.
pub(super) fn footnote(text: &str, tone: ViewTone) -> Div {
    let p = theme::palette();
    div()
        .w_full()
        .max_w(px(820.0))
        .pt(px(4.0))
        .text_size(px(13.0))
        .line_height(px(19.0))
        .text_color(look::tone_text(tone, p.text_tertiary))
        .child(text.to_owned())
}

impl Pane {
    pub(super) fn text_node(
        &mut self,
        key: &str,
        text: &str,
        style: ViewTextStyle,
        tone: ViewTone,
        clamp: Option<u8>,
        cx: &mut Context<Self>,
    ) -> Div {
        let p = theme::palette();
        let block = match style {
            ViewTextStyle::Body => div()
                .text_size(px(15.0))
                .line_height(px(24.0))
                .text_color(look::tone_text(tone, p.text_secondary)),
            // `text-sm text-tentacle-text-secondary` : la phrase sous un titre de la référence (« Plus de 20 000
            // titres », « Les films et épisodes de ce que vous avez demandé. »).
            ViewTextStyle::Caption => div()
                .text_size(px(14.0))
                .line_height(px(20.0))
                .text_color(look::tone_text(tone, p.text_secondary)),
            // Le grand titre d'une page (`text-3xl font-extrabold tracking-tight` : « Tout le catalogue »).
            ViewTextStyle::Title => div()
                .font_family(FONT_DISPLAY)
                .text_size(px(30.0))
                .line_height(px(36.0))
                .font_weight(WEIGHT_EXTRABOLD)
                .text_color(look::tone_text(tone, p.text_primary)),
            // L'intertitre d'une page : la taille d'un titre de section.
            ViewTextStyle::Heading => div()
                .font_family(FONT_DISPLAY)
                .text_size(px(20.0))
                .line_height(px(28.0))
                .font_weight(WEIGHT_BOLD)
                .text_color(look::tone_text(tone, p.text_primary)),
        };
        let lines = clamp.map(usize::from).filter(|lines| *lines > 0);
        let long = lines.is_some_and(|lines| {
            text.chars().count() > lines * CLAMP_CHARS_PER_LINE || text.matches('\n').count() >= lines
        });
        let open = self.ui.unclamped.contains(key);
        let mut block = block
            .w_full()
            .max_w(px(820.0))
            .flex()
            .flex_col()
            .gap(px(6.0))
            .child(paragraphs(text, 8.0, lines.filter(|_| long && !open)));
        if long {
            let toggle = key.to_owned();
            block = block.child(
                div()
                    .id(look::id(key, "more"))
                    .text_size(px(13.0))
                    .font_weight(WEIGHT_SEMIBOLD)
                    .text_color(p.accent)
                    .cursor_pointer()
                    .hover(|style| style.opacity(0.8))
                    .child(if open {
                        t!("extensionViews:readLess")
                    } else {
                        t!("extensionViews:readMore")
                    })
                    .on_click(cx.listener(move |pane, _, _, cx| {
                        if !pane.ui.unclamped.remove(&toggle) {
                            pane.ui.unclamped.insert(toggle.clone());
                        }
                        cx.notify();
                    })),
            );
        }
        block
    }

    /// Une section : son titre (repliable si la vue le dit), sa phrase, ses gestes à droite.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn section_node(
        &mut self,
        key: &str,
        title: Option<&str>,
        subtitle: Option<&str>,
        glyph: Option<&str>,
        collapsed: Option<bool>,
        actions: &[ViewAction],
        children: &[ViewNode],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let p = theme::palette();
        // Un sous-titre qui n'est qu'un COMPTE (« 5 ») s'écrit à côté du titre, en gris (« En cours 5 »).
        let count = subtitle.filter(|said| (1..=6).contains(&said.len()) && said.chars().all(|c| c.is_ascii_digit()));
        let subtitle = subtitle.filter(|_| count.is_none());
        let folded = collapsed.is_some_and(|declared| self.ui.is_collapsed(key, declared));
        // Une RANGÉE titrée : le « Tout voir » de sa grille monte dans l'en-tête, en lien d'accent.
        let see_all = match children {
            [
                ViewNode::Grid {
                    see_all: Some(see_all), ..
                },
            ] if title.is_some() => Some(see_all.clone()),
            _ => None,
        };
        // Un segmenté `align: end` en tête des enfants d'une section titrée monte À DROITE de son titre
        // (« Filmographie 174 … Tout · Films · Séries » de la référence).
        let lifted = title.is_some()
            && matches!(
                children.first(),
                Some(ViewNode::Tabs {
                    style: ViewTabsStyle::Segmented,
                    align: ViewAlign::End,
                    ..
                })
            );
        let mut section = div().w_full().flex().flex_col().gap(px(14.0));
        if title.is_some() || subtitle.is_some() || !actions.is_empty() {
            let mut words = div().min_w_0().flex_1().flex().flex_col().gap(px(2.0));
            if let Some(title) = title {
                let mut line = div()
                    .id(look::id(key, "title"))
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    // Dans un panneau de la colonne de côté : le titre d'un panneau (17 demi-gras, `DetailInfo`).
                    .map(|line| {
                        if super::columns::in_aside() {
                            line.text_size(px(17.0))
                                .line_height(px(24.0))
                                .font_weight(WEIGHT_SEMIBOLD)
                        } else if key.contains(".s") {
                            // Une section DANS une étape (« Faire à la main », repliable) : un intitulé discret.
                            line.text_size(px(14.0))
                                .line_height(px(20.0))
                                .font_weight(WEIGHT_SEMIBOLD)
                        } else {
                            line.font_family(FONT_DISPLAY)
                                .text_size(px(20.0))
                                .line_height(px(28.0))
                                .font_weight(WEIGHT_BOLD)
                        }
                    })
                    .text_color(p.text_primary)
                    .children(
                        glyph
                            .and_then(look::glyph)
                            .map(|glyph| icon(glyph, px(20.0), p.brand_light)),
                    )
                    .child(title.to_owned())
                    .children(count.map(|count| {
                        div()
                            .font_family(FONT_TEXT)
                            .text_size(px(15.0))
                            .font_weight(WEIGHT_MEDIUM)
                            .text_color(p.text_tertiary)
                            .child(count.to_owned())
                    }));
                if let Some(declared) = collapsed {
                    let toggle = key.to_owned();
                    line = line
                        .cursor_pointer()
                        .child(icon(
                            if folded { Icon::CaretRight } else { Icon::CaretDown },
                            px(16.0),
                            p.text_tertiary,
                        ))
                        .on_click(cx.listener(move |pane, _, _, cx| {
                            let now = pane.ui.is_collapsed(&toggle, declared);
                            pane.ui.collapsed.insert(toggle.clone(), !now);
                            cx.notify();
                        }));
                }
                words = words.child(line);
            }
            if let Some(subtitle) = subtitle {
                words = words.child(
                    div()
                        .text_size(px(13.0))
                        .line_height(px(19.0))
                        .text_color(p.text_tertiary)
                        .child(subtitle.to_owned()),
                );
            }
            let mut head = div().w_full().flex().items_center().gap(px(12.0)).child(words);
            if !actions.is_empty() || see_all.is_some() || lifted {
                let mut tools = div().flex_none().flex().items_center().gap(px(8.0));
                if lifted {
                    tools = tools.child(self.node(&children[0], &format!("{key}.0"), window, cx));
                }
                for action in actions {
                    tools = tools.child(self.action_button_sized(action, key, ButtonSize::Small, cx));
                }
                if let Some(see_all) = &see_all {
                    tools = tools.child(self.see_all_link(see_all, &format!("{key}.0"), cx));
                }
                head = head.child(tools);
            }
            section = section.child(head);
        }
        if folded {
            return section;
        }
        match (see_all, children) {
            (Some(_), [grid]) => section.child(self.grid_node(&format!("{key}.0"), grid, true, window, cx)),
            // Le segmenté monté : les autres enfants gardent LEUR clé (leur place dans la section).
            _ if lifted => {
                let rest: Vec<_> = (1..children.len())
                    .map(|index| self.node(&children[index], &format!("{key}.{index}"), window, cx))
                    .collect();
                section.children(rest)
            }
            _ => section.children(self.nodes(children, key, window, cx)),
        }
    }

    /// Un avis : le filet et l'icône de son ton, son titre, sa phrase, ses gestes.
    pub(super) fn notice_node(
        &mut self,
        key: &str,
        tone: ViewTone,
        title: Option<&str>,
        text: &str,
        actions: &[ViewAction],
        cx: &mut Context<Self>,
    ) -> Div {
        let p = theme::palette();
        let ink = look::tone(tone);
        let glyph = match tone {
            ViewTone::Success => Icon::CheckCircle,
            ViewTone::Warning => Icon::Warning,
            ViewTone::Danger => Icon::WarningCircle,
            ViewTone::Neutral | ViewTone::Info | ViewTone::Brand => Icon::Info,
        };
        let mut words = div().min_w_0().flex_1().flex().flex_col().gap(px(4.0));
        if let Some(title) = title {
            words = words.child(
                div()
                    .text_size(px(14.0))
                    .font_weight(WEIGHT_SEMIBOLD)
                    .text_color(p.text_primary)
                    .child(title.to_owned()),
            );
        }
        words = words.child(
            div()
                .text_size(px(13.0))
                .line_height(px(19.0))
                .text_color(p.text_secondary)
                .child(paragraphs(text, 4.0, None)),
        );
        if let Some(row) = self.action_row(actions, key, cx) {
            words = words.child(row.mt(px(8.0)));
        }
        div()
            .w_full()
            .p(px(14.0))
            .flex()
            .items_start()
            .gap(px(12.0))
            .rounded(theme::RADIUS_LG)
            .bg(ink.fill)
            .border_1()
            .border_color(gpui::Rgba { a: 0.35, ..ink.strong })
            .child(div().mt(px(1.0)).child(icon(glyph, px(18.0), ink.strong)))
            .child(words)
    }
}
