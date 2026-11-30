//! LA NOTE ET LES FAITS — `DetailScoreline.tsx`, `DetailMetadata.tsx` : la note du public en grand
//! et les états vrais (signet, cœur, coche, dans l'ordre des cartes) ; la ligne de faits (classement,
//! année · durée · saisons · état) ; les genres, des liens discrets vers la recherche.
use gpui::{AnyElement, Div, Rgba, SharedString, div, prelude::*, px};
use tentacle_client::FicheView;
use tentacle_gpui_kit::theme::{self, TextScaleExt, ThemeMode};
use tentacle_gpui_kit::{Icon, i18n, icon, route, t};

use super::stage::Lines;
use super::title::secondary;
use crate::text::{Face, tracked};

/// `ON_MEDIA_ACCENT_TEXT` (`text-[#E58CF0]`) : la teinte d'un état ALLUMÉ posé sur une image.
pub const ON_MEDIA_ACCENT: Rgba = theme::hex(0xE58CF0);

/// `.chip.chip-on-media` (`chips.css`) : la puce posée sur une image — 24 de haut, 12 / 600.
pub fn chip() -> Div {
    let p = theme::palette_of(ThemeMode::Dark);
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(5.0))
        .h(px(24.0))
        .px(px(8.0))
        .rounded(theme::RADIUS_SM)
        // `rgba(11, 11, 12, 0.72)` (`.chip-on-media`).
        .bg(theme::hex_alpha(0x0B0B0C, 0.72))
        .text_size(px(12.0))
        .line_height(px(12.0))
        .font_weight(theme::WEIGHT_SEMIBOLD)
        .text_color(p.on_media_primary)
        .whitespace_nowrap()
}

/// `MetaChip` : la petite puce de qualité ou de langue (`!h-[18px] !px-1.5 !text-[10px] uppercase
/// tracking-[0.08em]`).
pub fn meta_chip(label: &str, ink: Rgba) -> Div {
    let face = Face::text(10.0, 10.0, theme::WEIGHT_SEMIBOLD, 0.8, ink);
    chip()
        .h(px(18.0))
        .px(px(6.0))
        .child(tracked(&label.to_uppercase(), face))
}

fn status_pill(glyph: Icon, label: String) -> Div {
    // `lg-status-pill chip chip-on-media h-7 px-2.5`.
    chip()
        .h(px(28.0))
        .px(px(10.0))
        .child(icon(glyph, px(14.0), ON_MEDIA_ACCENT))
        .child(label)
}

/// La note du public en grand, puis les états du compte.
pub fn scoreline(view: &FicheView, lines: &mut Lines) -> Option<AnyElement> {
    let p = theme::palette_of(ThemeMode::Dark);
    let data = &view.user_data;
    let statuses: Vec<Div> = [
        (data.watchlist, Icon::BookmarkSimpleFill, "cards:status.watchlist"),
        (data.favorite, Icon::HeartFill, "cards:status.favorite"),
        (data.played, Icon::CheckCircleFill, "cards:status.watched"),
    ]
    .into_iter()
    .filter(|(on, _, _)| *on)
    .map(|(_, glyph, key)| status_pill(glyph, i18n::tr(key)))
    .collect();
    if view.community_rating.is_none() && statuses.is_empty() {
        return None;
    }
    let rating = view.community_rating.map(|score| {
        // `title={t("media:detailCommunityScore")}` (H-6) : la bulle dit d'où vient la note.
        div()
            .id("detail.communityScore")
            .tooltip(tentacle_gpui_kit::components::tip(i18n::tr(
                "media:detailCommunityScore",
            )))
            .flex()
            .items_center()
            .gap(px(8.0))
            .child(icon(Icon::StarFill, px(20.0), p.on_media_primary))
            // `font-display text-[1.625rem] font-bold leading-none tracking-tight` : −0,65 px.
            .child(tracked(
                &format!("{score:.1}"),
                Face {
                    family: theme::FONT_DISPLAY,
                    weight: theme::WEIGHT_BOLD,
                    size: 26.0,
                    line_height: 26.0,
                    tracking: -0.65,
                    color: p.on_media_primary,
                },
            ))
            .child(
                div()
                    .self_end()
                    .pb(px(2.0))
                    .text_size(px(12.0))
                    .line_height(px(16.0))
                    .font_weight(theme::WEIGHT_MEDIUM)
                    .text_color(secondary())
                    .child("/10"),
            )
    });
    let line = div()
        .mt(px(20.0))
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(16.0))
        .gap_y(px(12.0))
        .children(rating)
        .when(!statuses.is_empty(), |d| {
            d.child(div().flex().flex_wrap().items_center().gap(px(8.0)).children(statuses))
        });
    Some(lines.rise("detail-scoreline", line))
}

/// La ligne de faits, lue d'un trait.
pub fn metadata(view: &FicheView, lines: &mut Lines) -> Option<AnyElement> {
    let p = theme::palette_of(ThemeMode::Dark);
    let series = view.kind == "Series";
    let mut facts: Vec<String> = Vec::new();
    if let Some(year) = view.year {
        facts.push(format!("{year}"));
    }
    if let Some(runtime) = view.meta.runtime.clone() {
        facts.push(runtime);
    }
    if series && let Some(count) = view.season_count {
        facts.push(t!("common:seasonsCount", count = count));
    }
    if series && let Some(status) = &view.status {
        facts.push(if status == "Continuing" {
            i18n::tr("common:ongoing")
        } else {
            i18n::tr("common:ended")
        });
    }
    let mut row = div()
        .mt(px(16.0))
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(10.0))
        .gap_y(px(8.0))
        // `text-[0.9375rem]` : 15 / 22,5.
        .text_size(px(15.0))
        .line_height(px(22.5))
        .text_color(secondary());
    if let Some(rating) = &view.official_rating {
        row = row.child(chip().child(rating.clone()));
    }
    for (index, fact) in facts.into_iter().enumerate() {
        if index > 0 {
            row = row.child(div().text_color(p.on_media_muted).child("·"));
        }
        let fact = div().child(fact);
        row = row.child(if index == 0 {
            fact.font_weight(theme::WEIGHT_MEDIUM).text_color(p.on_media_primary)
        } else {
            fact
        });
    }
    // La qualité puis le canal son : la puce commune des cartes (`PremiumQualityBadges`, `MetaChip`).
    if !view.meta.chips.is_empty() {
        row = row.child(
            div().flex().items_center().gap(px(6.0)).children(
                view.meta
                    .chips
                    .iter()
                    .map(|chip| meta_chip(&chip.text, p.on_media_primary)),
            ),
        );
    }
    Some(lines.rise("detail-metadata", row))
}

/// Un mot dans une adresse : ce qui la couperait est échappé.
fn query_escape(text: &str) -> String {
    text.bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (byte as char).to_string(),
            b' ' => "+".to_owned(),
            other => format!("%{other:02X}"),
        })
        .collect()
}

/// Les genres (cinq au plus) : chacun ouvre son parcours dans la recherche — hors ligne (`linked`
/// faux), du texte seul.
pub fn genres(view: &FicheView, linked: bool, lines: &mut Lines) -> Option<AnyElement> {
    if view.genres.is_empty() {
        return None;
    }
    let p = theme::palette_of(ThemeMode::Dark);
    let mut row = div()
        .mt(px(10.0))
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(8.0))
        .text_scale(theme::TEXT_SM)
        .text_color(p.on_media_muted);
    for (index, genre) in view.genres.iter().take(5).enumerate() {
        if index > 0 {
            row = row.child("·");
        }
        let address = format!("/search?genre={}", query_escape(genre));
        row = row.child(
            div()
                .id(SharedString::from(format!("detail.genre.{index}")))
                .text_color(secondary())
                .child(genre.clone())
                .when(linked, |genre| {
                    genre
                        .cursor_pointer()
                        .hover(|style| style.text_color(p.on_media_primary).underline())
                        .on_click(move |_, _, cx| route::navigate(address.as_str(), cx))
                }),
        );
    }
    Some(lines.rise("detail-genres", row))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn genre_dans_une_adresse() {
        assert_eq!(query_escape("Science-Fiction"), "Science-Fiction");
        assert_eq!(query_escape("Action & Aventure"), "Action+%26+Aventure");
        assert_eq!(query_escape("Comédie"), "Com%C3%A9die");
    }
}
