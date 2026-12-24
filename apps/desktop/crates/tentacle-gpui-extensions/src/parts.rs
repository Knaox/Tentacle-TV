//! Les petites pièces que plusieurs nœuds partagent : l'anneau d'attente, le texte en paragraphes.
use std::time::Duration;

use gpui::{
    Animation, AnimationExt, Div, ElementId, IntoElement, Rgba, Transformation, div, percentage, prelude::*, px,
};
use tentacle_gpui_kit::i18n::{self, Lang};
use tentacle_gpui_kit::wheel::HorizontalTrack;
use tentacle_gpui_kit::{Icon, icon};

/// L'anneau d'attente (`animate-spin` : un tour par seconde, linéaire), de `size` points.
pub fn spinner(id: impl Into<ElementId>, size: f32, color: Rgba) -> impl IntoElement {
    icon(Icon::SpinnerRing, px(size), color).opacity(0.8).with_animation(
        id,
        Animation::new(Duration::from_secs(1)).repeat(),
        |ring, turn| ring.with_transformation(Transformation::rotate(percentage(turn))),
    )
}

/// Un texte de l'extension en PARAGRAPHES : chaque ligne du texte est un bloc (du texte nu, jamais
/// de balisage) ; `lines` : le plafond de lignes de chaque bloc quand le texte est replié.
pub fn paragraphs(text: &str, gap: f32, clamp: Option<usize>) -> Div {
    let mut column = div().w_full().flex().flex_col().gap(px(gap));
    let blocks: Vec<&str> = text.split('\n').filter(|line| !line.trim().is_empty()).collect();
    match clamp {
        // Replié : tout le texte dans UN bloc plafonné (le plafond compte les lignes à l'écran).
        Some(lines) => {
            column = column.child(div().w_full().line_clamp(lines).text_ellipsis().child(blocks.join(" ")));
        }
        None => {
            for block in blocks {
                column = column.child(div().w_full().child(block.to_owned()));
            }
        }
    }
    column
}

/// Un nombre écrit par l'extension (« 6.3 »), dans la langue de l'app (« 6,3 »). PUR.
pub fn decimal(number: &str) -> String {
    match i18n::current_lang() {
        Lang::Fr => number.replace('.', ","),
        Lang::En => number.to_owned(),
    }
}

/// La première lettre en capitale (« décembre 2026 » en tête de page). PUR.
pub fn capital(text: &str) -> String {
    let mut letters = text.chars();
    letters
        .next()
        .map_or_else(String::new, |first| first.to_uppercase().chain(letters).collect())
}

/// Une part de 0 à 1 en pourcentage entier, dans la langue de l'app (« 72 % », « 72% »).
pub fn percent(share: f64) -> String {
    let whole = (share.clamp(0.0, 1.0) * 100.0).floor();
    match i18n::current_lang() {
        Lang::Fr => format!("{whole:.0}\u{202f}%"),
        Lang::En => format!("{whole:.0}%"),
    }
}

/// La PISTE d'une rangée horizontale (une rangée de cases) : elle défile de côté par la piste du
/// kit — une molette verticale la traverse, seul le geste horizontal la fait défiler (F-6).
pub fn track(id: impl Into<ElementId>) -> gpui::Stateful<Div> {
    div().id(id).w_full().flex().horizontal_track()
}
