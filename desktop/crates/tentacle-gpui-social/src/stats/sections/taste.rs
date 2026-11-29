//! « Ce que vous aimez » (`TasteSection.tsx`) et « À voir » (`PotentialTile.tsx`) : les titres qui
//! pèsent le plus dans le goût, en rangée d'affiches (2:3, 132) avec leurs raisons (deux au plus),
//! puis les avis comptés ; « Affiner mes goûts » mène à la pile de swipe. Profil encore vide : la
//! phrase « se construit ». « À voir » : le compte des titres seulement gardés dans Ma liste, quelques
//! affiches, « Ma liste ». Les adresses des affiches viennent du MOTEUR (`StatsPage.taste_posters`).
//! Écarts : un titre hors bibliothèque n'ouvre rien (pas la fiche d'une extension de demande) ; la rangée passe à la
//! ligne au lieu de défiler.
use gpui::{
    App, Div, FontWeight, InteractiveElement, IntoElement, ParentElement, SharedString, StatefulInteractiveElement,
    Styled, div, linear_color_stop, linear_gradient, px,
};
use serde_json::Value;
use tentacle_client::StatsPage;
use tentacle_gpui_kit::images::{ImageBox, Placeholder};
use tentacle_gpui_kit::{Icon, icon, route, t, theme};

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

/// Une pilule de `--surface-2` cerclée (`Affiner mes goûts`, `Ma liste`).
pub(super) fn pill(
    id: &'static str,
    lead: Option<Icon>,
    label: String,
    tail: Option<Icon>,
    target: &'static str,
) -> impl IntoElement {
    let p = theme::palette();
    let mut button = div()
        .id(id)
        .h(px(36.0))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(6.0))
        .px(px(16.0))
        .rounded(theme::RADIUS_PILL)
        .bg(p.surface_2)
        .border_1()
        .border_color(p.border_strong)
        .text_size(px(14.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(p.text_secondary)
        .cursor_pointer()
        .hover(move |style| style.text_color(p.text_primary));
    if let Some(lead) = lead {
        button = button.child(icon(lead, px(15.0), p.text_secondary));
    }
    button = button.child(label);
    if let Some(tail) = tail {
        button = button.child(icon(tail, px(16.0), p.text_secondary));
    }
    button.on_click(move |_, _, cx: &mut App| route::navigate(target, cx))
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
            .display_size(gpui::size(px(132.0), px(198.0)))
            .placeholder(Placeholder::None)
            .into_any_element(),
        None => icon(Icon::FilmSlate, px(28.0), p.text_tertiary).into_any_element(),
    };
    let mut card = div()
        .id(SharedString::from(format!("stats-taste-{index}")))
        .w(px(132.0))
        .flex_none();
    if target.is_some() {
        card = card.cursor_pointer();
    }
    card.child(
        div()
            .w(px(132.0))
            .h(px(198.0))
            .rounded(theme::RADIUS_XL)
            .overflow_hidden()
            .bg(p.fill_soft)
            .border_1()
            .border_color(p.border_subtle)
            .flex()
            .items_center()
            .justify_center()
            .child(image),
    )
    .child(
        div()
            .mt(px(8.0))
            .line_clamp(2)
            .text_size(px(13.0))
            .line_height(px(17.0))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(p.text_primary)
            .child(name),
    )
    .child(
        div()
            .mt(px(2.0))
            .text_size(px(12.0))
            .text_color(p.text_tertiary)
            .child(reasons(title)),
    )
    .on_click(move |_, _, cx: &mut App| {
        if let Some(target) = &target {
            route::navigate(target.as_str(), cx);
        }
    })
}

/// La section entière : sans carte quand il y a des affiches (titre des rangées de l'accueil), en
/// carte quand le profil se construit.
pub fn taste(stats: &StatsPage, raw: &Value) -> Div {
    let p = theme::palette();
    let taste = &raw["taste"];
    let loved = taste["loved"].as_array().cloned().unwrap_or_default();
    let refine = pill(
        "stats-taste-refine",
        Some(Icon::SlidersHorizontal),
        t!("stats:tasteRefine"),
        None,
        "/recommendations/refine",
    );
    if taste["available"].as_bool() != Some(true) || loved.is_empty() {
        return super::card()
            .p(px(24.0))
            .child(
                div()
                    .mb(px(16.0))
                    .flex()
                    .flex_wrap()
                    .items_start()
                    .justify_between()
                    .gap(px(16.0))
                    .child(
                        div()
                            .text_size(px(15.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text_primary)
                            .child(t!("stats:tasteTitle")),
                    )
                    .child(refine),
            )
            .child(
                div()
                    .text_size(px(14.0))
                    .text_color(p.text_tertiary)
                    .child(t!("stats:tasteUnavailable")),
            );
    }
    let head = div()
        .mb(px(12.0))
        .flex()
        .flex_wrap()
        .items_end()
        .justify_between()
        .gap(px(16.0))
        .child(
            div()
                .flex()
                .items_start()
                .gap(px(10.0))
                .min_w_0()
                .child(
                    div()
                        .mt(px(4.0))
                        .w(px(3.0))
                        .h(px(20.0))
                        .flex_none()
                        .rounded(theme::RADIUS_PILL)
                        .bg(linear_gradient(
                            180.0,
                            linear_color_stop(p.brand, 0.0),
                            linear_color_stop(p.brand_accent, 1.0),
                        )),
                )
                .child(
                    div()
                        .min_w_0()
                        .child(
                            div()
                                .text_size(px(20.0))
                                .line_height(px(28.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(p.text_primary)
                                .child(t!("stats:tasteTitle")),
                        )
                        .child(
                            div()
                                .mt(px(2.0))
                                .text_size(px(13.0))
                                .text_color(p.text_tertiary)
                                .child(t!("stats:tasteHint")),
                        ),
                ),
        )
        .child(refine);
    let rail = div().flex().flex_wrap().gap(px(16.0)).children(
        loved
            .iter()
            .enumerate()
            .map(|(index, title)| poster(index, title, stats.taste_posters.get(index).cloned().flatten())),
    );
    let mut section = div().child(head).child(rail);
    if let Some(signals) = signals(taste) {
        section = section.child(signals);
    }
    section
}
