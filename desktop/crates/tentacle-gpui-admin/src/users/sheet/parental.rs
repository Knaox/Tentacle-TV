//! Le contrôle parental d'un compte (`ParentalBody.tsx`), dans l'ordre et les mots de l'onglet de
//! Jellyfin : classification maximale, types non classés bloqués, étiquettes autorisées,
//! étiquettes bloquées, programme d'accès. Chaque geste s'écrit aussitôt ; c'est Jellyfin qui
//! l'applique, et le serveur en filtre aussi les titres hors bibliothèque.
use gpui::{
    Context, Div, InteractiveElement, ParentElement, SharedString, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder, px,
};
use serde_json::{Map, Value, json};
use tentacle_client::{AdminUserSheet, parental_model};
use tentacle_gpui_kit::components::Select;
use tentacle_gpui_kit::{bench, t, theme};

use super::UserSheet;
use super::bodies::{body, strings};
use super::rows::{check_mark, labelled, right_error};

const NONE: &str = "none";

/// La clé d'un niveau de la table (un score, et sa sous-classification s'il en a une).
fn rating_key(score: f64, sub_score: Option<f64>) -> String {
    match sub_score {
        Some(sub) => format!("{score}:{sub}"),
        None => format!("{score}"),
    }
}

impl UserSheet {
    pub(super) fn parental_body(&self, rights: &Value, view: &AdminUserSheet, cx: &mut Context<Self>) -> Div {
        body()
            .child(self.rating_field(rights, view, cx))
            .child(self.unrated_field(rights, view, cx))
            .child(self.tags_field("allowedTags", rights, view, cx))
            .child(self.tags_field("blockedTags", rights, view, cx))
            .child(self.schedules_field(rights, view, cx))
    }

    /// `RatingSelect` : la classification maximale, un niveau par ligne, du plus permissif au plus
    /// strict ; une note posée que la table ne connaît pas reste affichée.
    fn rating_field(&self, rights: &Value, view: &AdminUserSheet, cx: &mut Context<Self>) -> Div {
        // La table du moteur : un niveau par ligne, tous ses noms réunis par « / », déjà triée.
        let score = rights["maxParentalRating"].as_f64();
        let sub_score = rights["maxParentalSubRating"].as_f64();
        let current = score.map(|score| rating_key(score, sub_score));
        let known = |key: &str| {
            view.ratings
                .iter()
                .any(|choice| rating_key(choice.score, choice.sub_score) == key)
        };
        // Une sous-classification que la table ignore : le niveau du score seul, s'il existe.
        let current = current
            .filter(|key| known(key))
            .or_else(|| score.map(|score| rating_key(score, None)));
        let unknown = current.clone().filter(|key| !known(key));
        let pending = self.is_pending("maxParentalRating") || self.is_pending("maxParentalSubRating");
        let mut select = Select::new(
            "right-parental-rating",
            current.clone().unwrap_or_else(|| NONE.to_owned()),
        )
        .disabled(pending)
        .option(NONE, t!("userRights:values.noLimit"));
        if let (Some(key), Some(score)) = (&unknown, score) {
            select = select.option(key.clone(), t!("userRights:parental.unknownRating", score = score));
        }
        let choices: Vec<(String, f64, Option<f64>)> = view
            .ratings
            .iter()
            .map(|choice| {
                (
                    rating_key(choice.score, choice.sub_score),
                    choice.score,
                    choice.sub_score,
                )
            })
            .collect();
        for choice in &view.ratings {
            select = select.option(rating_key(choice.score, choice.sub_score), choice.label.clone());
        }
        let sheet = cx.entity().downgrade();
        let select = select.on_select(move |key, _, cx| {
            let picked = choices.iter().find(|(choice, ..)| choice == key);
            let mut patch = Map::new();
            patch.insert(
                "maxParentalRating".to_owned(),
                picked.map_or(Value::Null, |(_, score, _)| json!(score)),
            );
            patch.insert(
                "maxParentalSubRating".to_owned(),
                picked
                    .and_then(|(_, _, sub)| *sub)
                    .map_or(Value::Null, |sub| json!(sub)),
            );
            sheet.update(cx, |sheet, cx| sheet.write(patch, false, cx)).ok();
        });
        labelled(
            t!("userRights:fields.maxParentalRating.label"),
            t!("userRights:fields.maxParentalRating.hint"),
        )
        .child(div().mt(px(8.0)).child(select))
        .children(right_error(self.error_for("maxParentalRating")))
    }

    /// `UnratedTypesField` : les types bloqués quand un titre n'a pas de classification — les cases
    /// du tableau de bord de Jellyfin, dans son ordre et dans ses mots, sur deux colonnes.
    fn unrated_field(&self, rights: &Value, view: &AdminUserSheet, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let value = strings(rights, "blockUnratedItems");
        // Un type posé par l'API que le tableau de bord ne propose pas reste visible, et décochable.
        let shown = parental_model::unrated_types_shown(&view.unrated_types, &value);
        let pending = self.is_pending("blockUnratedItems");
        let cells = shown.into_iter().map(|kind| {
            let on = value.contains(&kind);
            let current = value.clone();
            let key = kind.clone();
            div()
                .id(SharedString::from(format!("right-unrated-{kind}")))
                .w_1_2()
                .min_h(px(36.0))
                .flex()
                .items_center()
                .gap(px(10.0))
                .px(px(4.0))
                .rounded(theme::RADIUS_MD)
                .text_size(px(14.0))
                .text_color(p.text_secondary)
                .when(pending, |cell| cell.opacity(0.6))
                .when(!pending, |cell| {
                    cell.cursor_pointer()
                        .hover(|style| style.text_color(theme::palette().text_primary))
                        .on_click(cx.listener(move |sheet, _, _, cx| {
                            let next = parental_model::toggle_in_list(&current, &key, !on);
                            sheet.write_field("blockUnratedItems", json!(next), cx);
                        }))
                })
                .relative()
                .children(bench::probe(format!("right-unrated-{kind}")))
                .child(check_mark(on, false))
                .child(t!(&format!("userRights:parental.unrated.{kind}")))
        });
        let cells: Vec<_> = cells.collect();
        labelled(
            t!("userRights:fields.blockUnratedItems.label"),
            t!("userRights:fields.blockUnratedItems.hint"),
        )
        .child(div().mt(px(8.0)).flex().flex_wrap().children(cells))
        .children(right_error(self.error_for("blockUnratedItems")))
    }
}
