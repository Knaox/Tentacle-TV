//! « Ce que vous aimez » (`TasteSection.tsx`) et « À voir » (`PotentialTile.tsx`) : les titres qui
//! pèsent le plus dans le goût, en rangée d'affiches (2:3, 132) avec leurs raisons (deux au plus),
//! puis les avis comptés ; « Affiner mes goûts » mène à la pile de swipe. Profil encore vide : la
//! phrase « se construit ». « À voir » : le compte des titres seulement gardés dans Ma liste, quelques
//! affiches, « Ma liste ». Les adresses des affiches viennent du MOTEUR (`StatsPage.taste_posters`).
//! Écarts : un titre hors bibliothèque n'ouvre rien (pas la fiche d'une extension de demande) ; la rangée passe à la
//! ligne, elle ne défile pas.
use gpui::{
    App, Div, FontWeight, InteractiveElement, IntoElement, ParentElement, SharedString, StatefulInteractiveElement,
    Styled, div, px,
};
use serde_json::Value;
use tentacle_client::StatsPage;
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant};
use tentacle_gpui_kit::images::{ImageBox, Placeholder};
use tentacle_gpui_kit::{Icon, icon, route, t, theme};

use super::super::look::{SECTION_GAP, heading};

mod potential;
mod signals;

pub use potential::potential;
use signals::signals;

fn reasons(title: &Value) -> String {
    title["reasons"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .take(2)
        .map(|reason| match (reason, title["rating"].as_f64()) {
            ("rating", Some(rating)) => t!("stats:reason_rating", rating = rating),
            _ => t!(&format!("stats:reason_{reason}")),
        })
        .collect::<Vec<_>>()
        .join(" · ")
}

fn poster(index: usize, title: &Value, url: Option<String>) -> gpui::Stateful<Div> {
    let p = theme::palette();
    let name = title["title"].as_str().unwrap_or("").to_owned();
    let target = title["jellyfinId"]
        .as_str()
        .filter(|id| !id.is_empty())
        .map(|id| format!("/media/{id}"));
    let image = match url {
        Some(url) => ImageBox::new(SharedString::from(format!("stats-taste-img-{index}")), Some(url))
            .display_size(gpui::size(px(150.0), px(225.0)))
            .placeholder(Placeholder::None)
            .into_any_element(),
        None => icon(Icon::FilmSlate, px(28.0), p.text_tertiary).into_any_element(),
    };
    let mut card = div()
        .id(SharedString::from(format!("stats-taste-{index}")))
        .w(px(150.0))
        .flex_none();
    if target.is_some() {
        card = card.cursor_pointer();
    }
    card.child(
        div()
            .w(px(150.0))
            .h(px(225.0))
            .rounded(px(12.0))
            .overflow_hidden()
            .bg(p.surface_2)
            .flex()
            .items_center()
            .justify_center()
            .child(image),
    )
    .child(
        div()
            .mt(px(8.0))
            .line_clamp(2)
            .text_size(px(14.0))
            .line_height(px(17.0))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(p.text_primary)
            .child(name),
    )
    .child(
        div()
            .mt(px(2.0))
            .text_size(px(13.0))
            .text_color(p.text_tertiary)
            .child(reasons(title)),
    )
    .on_click(move |_, _, cx: &mut App| {
        if let Some(target) = &target {
            route::navigate(target.as_str(), cx);
        }
    })
}

/// La section entière : ses affiches et vos avis ; un profil qui se construit le dit.
pub fn taste(stats: &StatsPage, raw: &Value) -> Div {
    let taste = &raw["taste"];
    let loved = taste["loved"].as_array().map_or(&[][..], Vec::as_slice);
    let refine = Button::new("stats-taste-refine", t!("stats:tasteRefine"))
        .variant(ButtonVariant::Soft)
        .size(ButtonSize::Small)
        .icon(Icon::SlidersHorizontal)
        .on_click(|_, _, cx: &mut App| route::navigate("/recommendations/refine", cx));
    let ready = taste["available"].as_bool() == Some(true) && !loved.is_empty();
    let said = if ready {
        t!("stats:tasteHint")
    } else {
        t!("stats:tasteUnavailable")
    };
    let head = div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(14.0))
        .child(heading(t!("stats:tasteTitle"), Some(said)).max_w(px(760.0)))
        .child(refine);
    let section = div().mt(px(SECTION_GAP)).child(head);
    if !ready {
        return section;
    }
    let posters = loved
        .iter()
        .enumerate()
        .map(|(index, title)| poster(index, title, stats.taste_posters.get(index).cloned().flatten()));
    section
        .child(
            div()
                .mt(px(18.0))
                .flex()
                .flex_wrap()
                .gap_x(px(14.0))
                .gap_y(px(22.0))
                .children(posters),
        )
        .children(signals(taste))
}
