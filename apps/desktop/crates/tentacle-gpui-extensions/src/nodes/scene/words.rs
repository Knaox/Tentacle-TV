//! LES MOTS d'une scène : l'état et le surtitre, le titre géant, les faits (la note à son étoile), le texte, les gestes.
use gpui::{Context, Div, Pixels, div, prelude::*, px};
use tentacle_gpui_kit::cards::markers::star_ink;
use tentacle_gpui_kit::components::{ButtonSize, ButtonVariant, TitleSize, title};
use tentacle_gpui_kit::theme::{self, WEIGHT_650, WEIGHT_MEDIUM};
use tentacle_gpui_kit::title_logo::film_title;
use tentacle_gpui_kit::{Icon, icon};

use super::Shown;
use super::layout::{LINE, Layout};
use crate::pane::Pane;
use crate::{look, media};

const TEXT: f32 = 560.0;

/// « Film · 2026 · ★ 6.3 » → « Film », « 2026 », et la note à part. PUR, testé.
pub(super) fn split_facts(facts: &[&str]) -> (Vec<String>, Option<String>) {
    let mut note = None;
    let mut out = Vec::new();
    for part in facts.iter().flat_map(|fact| fact.split('·')) {
        let part = part.trim();
        match part.strip_prefix('★') {
            Some(rated) => note = Some(rated.trim().to_owned()),
            None if !part.is_empty() => out.push(part.to_owned()),
            None => {}
        }
    }
    (out, note)
}

/// La ligne de faits d'une scène, d'une fiche.
pub(in crate::nodes) fn facts_line(facts: &[&str]) -> Option<Div> {
    let (facts, note) = split_facts(facts);
    if facts.is_empty() && note.is_none() {
        return None;
    }
    let p = theme::palette();
    Some(
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x(px(14.0))
            .gap_y(px(4.0))
            .text_size(px(15.0))
            .line_height(px(24.0))
            .font_weight(WEIGHT_MEDIUM)
            .text_color(p.text_secondary)
            .children(facts.into_iter().map(|fact| div().child(fact)))
            .children(note.map(|note| {
                div()
                    .flex()
                    .items_center()
                    .gap(px(5.0))
                    .child(icon(Icon::StarFill, px(13.0), star_ink()))
                    .child(crate::parts::decimal(&note))
            })),
    )
}

impl Pane {
    pub(super) fn scene_words(
        &mut self,
        shown: &Shown<'_>,
        key: &str,
        at: &Layout,
        points: Pixels,
        width: Pixels,
        cx: &mut Context<Self>,
    ) -> Div {
        let p = theme::palette();
        let scope = format!("{key}/{}", shown.id);
        let mut over = div()
            .h(px(30.0))
            .flex()
            .items_center()
            .gap(px(12.0))
            .children(shown.badges.iter().map(look::badge_on_media));
        if let Some(eyebrow) = shown.eyebrow {
            over = over.child(
                div()
                    .text_size(px(15.0))
                    .font_weight(WEIGHT_650)
                    .text_color(p.accent)
                    .child(eyebrow.to_owned()),
            );
        }
        // Le logo du titre s'il en a un, sinon son nom en géant (`title_logo` : la même règle que partout).
        let written = title(shown.title.to_owned(), TitleSize::D0)
            .points(points)
            .max_width(width)
            .lines(at.title_lines)
            .color(p.text_primary);
        let logo = shown.logo.and_then(|logo| media::shown_url(logo, cx));
        let titled = film_title("ext-scene", shown.title.to_owned(), logo.as_deref(), written)
            .points(points)
            .room(width);
        let has_over = !shown.badges.is_empty() || shown.eyebrow.is_some();
        let mut words = div()
            .flex()
            .flex_col()
            .when(has_over, |words| words.child(over.mb(px(4.0))))
            .child(titled);
        let logos = media::logos(&scope, shown.logos, 26.0, 6, cx);
        if let Some(line) = facts_line(&shown.facts) {
            words = words.child(line.mt(px(14.0)).children(logos));
        } else {
            words = words.children(logos.map(|logos| logos.mt(px(14.0))));
        }
        if let Some(text) = shown.text.filter(|_| at.text_lines > 0) {
            words = words.child(
                div()
                    .mt(px(10.0))
                    .max_w(px(TEXT))
                    .text_size(px(16.0))
                    .line_height(px(LINE))
                    .text_color(p.text_secondary)
                    .line_clamp(at.text_lines)
                    .text_ellipsis()
                    .child(text.to_owned()),
            );
        }
        if shown.actions.is_empty() {
            return words;
        }
        let mut row = div().mt(px(20.0)).flex().flex_wrap().items_center().gap(px(10.0));
        for (index, action) in shown.actions.iter().enumerate() {
            if crate::nodes::is_mark(action) {
                row = row.child(self.mark_on_media(action, &scope, cx));
                continue;
            }
            // Le premier geste d'une scène en est le principal, quel que soit le ton que la vue lui donne.
            let variant = if index == 0 {
                ButtonVariant::Play
            } else {
                ButtonVariant::OnMedia
            };
            row = row.child(self.action_button_as(action, &scope, ButtonSize::Large, variant, cx));
        }
        words.child(row)
    }
}

#[cfg(test)]
mod tests {
    use super::split_facts;

    #[test]
    fn the_rating_leaves_the_facts_for_its_star() {
        let (facts, note) = split_facts(&["Film · 2026 · ★ 6.3"]);
        assert_eq!(
            (facts, note.as_deref()),
            (vec!["Film".into(), "2026".into()], Some("6.3"))
        );
        let (facts, note) = split_facts(&["Série", "2024 · 3 saisons"]);
        assert_eq!((facts.len(), note), (3, None));
        assert!(split_facts(&[]).0.is_empty());
    }
}
