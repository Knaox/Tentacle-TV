//! Un droit en NOMBRE (`NumberRight`) : le champ garde la saisie, « Enregistrer » (ou Entrée)
//! l'écrit — il ne part jamais à chaque touche ; la valeur relue le remplace ensuite. Les bornes
//! sont celles du contrat (`USER_RIGHTS_FIELDS`) : une valeur hors limites est dite tout de suite,
//! sans aller-retour — le serveur reste juge. Un débit se saisit en Mbit/s et s'écrit en bits.
use gpui::{AppContext, Context, Div, Entity, ParentElement, Styled, Window, div, px};
use serde_json::{Value, json};
use tentacle_client::{USER_RIGHTS_FIELDS, rights_bits_from_mbps, rights_mbps_from_bits};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, Field, InputEvent, InputState};
use tentacle_gpui_kit::{t, theme};

use super::UserSheet;
use super::rows::{labelled, right_error};

/// Les trois nombres de la fiche : le champ du contrat, et s'il se dit en Mbit/s.
const FIELDS: [(&str, bool); 3] = [
    ("maxActiveSessions", false),
    ("loginAttemptsBeforeLockout", false),
    ("remoteClientBitrateLimit", true),
];

pub(super) struct NumberDraft {
    field: &'static str,
    /// Un débit : décimales permises, Mbit/s à l'écran.
    bitrate: bool,
    input: Entity<InputState>,
    /// La valeur relue que le champ montre (`None` : pas encore posée).
    seen: Option<f64>,
}

pub(super) fn drafts(window: &mut Window, cx: &mut Context<UserSheet>) -> Vec<NumberDraft> {
    FIELDS
        .into_iter()
        .map(|(field, bitrate)| {
            let input = cx.new(|cx| InputState::new(window, cx));
            cx.subscribe_in(
                &input,
                window,
                move |sheet: &mut UserSheet, _, event: &InputEvent, _, cx| match event {
                    InputEvent::PressEnter { .. } => sheet.save_number(field, cx),
                    InputEvent::Change => cx.notify(),
                    _ => {}
                },
            )
            .detach();
            NumberDraft {
                field,
                bitrate,
                input,
                seen: None,
            }
        })
        .collect()
}

/// Un nombre comme JavaScript l'écrit (`2.5`, `3`).
fn shown(value: f64) -> String {
    if value.fract() == 0.0 {
        format!("{value:.0}")
    } else {
        format!("{value}")
    }
}

/// Ce que vaut la saisie : le nombre, s'il est bien formé (un entier, sauf un débit).
fn parse(draft: &str, decimals: bool) -> Option<f64> {
    let text = draft.trim().replace(',', ".");
    let parsed: f64 = text.parse().ok()?;
    (parsed.is_finite() && (decimals || parsed.fract() == 0.0)).then_some(parsed)
}

fn bounds(field: &str) -> (f64, f64) {
    USER_RIGHTS_FIELDS
        .iter()
        .find(|spec| spec.key == field)
        .map_or((0.0, f64::MAX), |spec| {
            (
                spec.min.unwrap_or(0) as f64,
                spec.max.map_or(f64::MAX, |max| max as f64),
            )
        })
}

impl NumberDraft {
    /// La valeur du contrat → celle de l'écran.
    fn on_screen(&self, value: f64) -> f64 {
        if self.bitrate {
            rights_mbps_from_bits(value)
        } else {
            value
        }
    }

    fn in_contract(&self, value: f64) -> f64 {
        if self.bitrate {
            rights_bits_from_mbps(value)
        } else {
            value
        }
    }

    /// La valeur relue, à l'écran.
    fn current(&self, rights: &Value) -> f64 {
        self.on_screen(rights[self.field].as_f64().unwrap_or(0.0))
    }
}

impl UserSheet {
    /// La valeur relue (après écriture, ou changée dans Jellyfin) remplace la saisie.
    pub(super) fn sync_numbers(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(rights) = self.sheet.get().and_then(|view| view.rights.clone()) else {
            return;
        };
        for draft in &mut self.numbers {
            let value = draft.current(&rights);
            if draft.seen != Some(value) {
                draft.seen = Some(value);
                draft
                    .input
                    .update(cx, |state, cx| state.set_value(shown(value), window, cx));
            }
        }
    }

    fn save_number(&mut self, field: &'static str, cx: &mut Context<Self>) {
        let Some(draft) = self.numbers.iter().find(|draft| draft.field == field) else {
            return;
        };
        let text = draft.input.read(cx).value().to_string();
        let (min, max) = bounds(field);
        let Some(parsed) = parse(&text, draft.bitrate) else {
            return;
        };
        let right = draft.in_contract(parsed);
        if right < min || right > max || draft.seen == Some(parsed) || self.is_pending(field) {
            return;
        }
        self.write_field(field, json!(right), cx);
    }

    /// `NumberRight` : libellé, aide, le champ (128, son unité au bout), « Enregistrer » s'il a changé.
    pub(super) fn number_right(
        &self,
        field: &'static str,
        suffix: Option<&'static str>,
        cx: &mut Context<Self>,
    ) -> Div {
        let p = theme::palette();
        let Some(draft) = self.numbers.iter().find(|draft| draft.field == field) else {
            return div();
        };
        let text = draft.input.read(cx).value().to_string();
        let (min, max) = bounds(field);
        let parsed = parse(&text, draft.bitrate);
        let in_range = parsed.is_some_and(|value| {
            let right = draft.in_contract(value);
            right >= min && right <= max
        });
        let changed = in_range && parsed != draft.seen;
        let local_error = if text.trim().is_empty() || in_range {
            None
        } else if parsed.is_some() {
            Some(t!(
                "userRights:number.range",
                min = shown(draft.on_screen(min)),
                max = shown(draft.on_screen(max))
            ))
        } else {
            Some(t!("userRights:number.invalid"))
        };
        let invalid = local_error.is_some();
        let error = local_error.or_else(|| self.error_for(field));
        let pending = self.is_pending(field);
        let mut input = Field::new(&draft.input).invalid(invalid);
        if let Some(suffix) = suffix {
            input = input.suffix(
                div()
                    .pr(px(12.0))
                    .text_size(px(12.0))
                    .text_color(p.text_tertiary)
                    .child(suffix),
            );
        }
        labelled(
            t!(&format!("userRights:fields.{field}.label")),
            t!(&format!("userRights:fields.{field}.hint")),
        )
        .child(
            div()
                .mt(px(8.0))
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(div().w(px(128.0)).flex_none().child(input))
                .children(changed.then(|| {
                    Button::new(
                        gpui::SharedString::from(format!("right-save-{field}")),
                        t!("userRights:number.save"),
                    )
                    .variant(ButtonVariant::Soft)
                    .size(ButtonSize::Small)
                    .disabled(pending)
                    .on_click(cx.listener(move |sheet, _, _, cx| sheet.save_number(field, cx)))
                })),
        )
        .children(right_error(error))
    }
}

/// Le suffixe d'un débit.
pub(super) const MBITS: &str = "Mbit/s";

#[cfg(test)]
mod tests {
    use super::{bounds, parse, shown};

    #[test]
    fn un_nombre_se_lit_avec_un_point_ou_une_virgule() {
        assert_eq!(parse("2,5", true), Some(2.5));
        assert_eq!(parse(" 12 ", false), Some(12.0));
        assert_eq!(parse("2.5", false), None, "un entier, sauf un débit");
        assert_eq!(parse("", true), None);
        assert_eq!(parse("abc", true), None);
        assert_eq!(shown(8.0), "8");
        assert_eq!(shown(2.5), "2.5");
    }

    #[test]
    fn les_bornes_sont_celles_du_contrat() {
        assert_eq!(bounds("maxActiveSessions"), (0.0, 1000.0));
        assert_eq!(bounds("loginAttemptsBeforeLockout").0, -1.0);
        assert_eq!(bounds("remoteClientBitrateLimit").0, 0.0);
    }
}
