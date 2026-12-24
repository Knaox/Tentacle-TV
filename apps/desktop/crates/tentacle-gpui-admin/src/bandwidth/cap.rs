//! Une LIMITE de débit (clients extérieurs, réseau local) : son interrupteur ; en vigueur, le débit à
//! l'affiche, son curseur et son champ, qui disent la même valeur.
use gpui::{Context, Div, IntoElement, ParentElement, Styled, Window, div, prelude::FluentBuilder, px};
use tentacle_gpui_kit::components::{ButtonSize, ButtonVariant, Field, IconButton, Range};
use tentacle_gpui_kit::{Icon, t};

use super::BandwidthCard;
use crate::pan;
use crate::switch::switch;

/// Le bout du curseur, en Mio/s ; un débit plus grand se tape, et l'emporte.
const TOP: f32 = 200.0;

impl BandwidthCard {
    /// Le débit réglé au curseur : la valeur entre dans le champ, rien ne part avant « Enregistrer ».
    fn slide(&mut self, external: bool, value: f32, window: &mut Window, cx: &mut Context<Self>) {
        let field = if external { &self.external } else { &self.internal };
        let said = format!("{}", value.round().max(1.0));
        field.update(cx, |state, cx| state.set_value(said, window, cx));
        self.invalid = false;
        cx.notify();
    }

    /// Une limite : son nom et son interrupteur ; en vigueur, le débit à l'affiche, son curseur, son champ.
    pub(super) fn row(&self, label: String, external: bool, cx: &mut Context<Self>) -> Div {
        let on = if external { self.external_on } else { self.internal_on };
        let field = if external { &self.external } else { &self.internal };
        let toggle = switch(
            if external {
                "bandwidth-external"
            } else {
                "bandwidth-internal"
            },
            on,
            false,
            true,
            cx.listener(move |card, _, _, cx| {
                if external {
                    card.external_on = !card.external_on;
                } else {
                    card.internal_on = !card.internal_on;
                }
                card.invalid = false;
                cx.notify();
            }),
        );
        let gestures = pan::aside()
            .when(!external, |gestures| {
                gestures.child(
                    IconButton::new("bandwidth-add-ip", Icon::Plus)
                        .size(ButtonSize::Small)
                        .variant(ButtonVariant::Ghost)
                        .title(t!("admin:bandwidthAddIp"))
                        .on_click(cx.listener(|card, _, _, cx| {
                            card.adding = !card.adding;
                            cx.notify();
                        })),
                )
            })
            .child(pan::hint(t!("admin:bandwidthLimit")))
            .child(toggle);
        let typed = field.read(cx).value().trim().to_owned();
        let value = typed.replace(',', ".").parse::<f32>().ok().filter(|v| v.is_finite());
        let state = if on {
            None
        } else {
            Some(t!("admin:bandwidthUnlimited").into())
        };
        let card = cx.entity().downgrade();
        div()
            .child(pan::line(None, label, state, Some(gestures.into_any_element())))
            .when(on, |row| {
                let shown = value.unwrap_or(1.0);
                let top = shown.max(TOP);
                let slider = Range::new(
                    if external {
                        "bandwidth-external-range"
                    } else {
                        "bandwidth-internal-range"
                    },
                    shown,
                    1.0..=top,
                )
                .step(1.0)
                .on_change(move |value, window, cx| {
                    let _ = card.update(cx, |card, cx| card.slide(external, value, window, cx));
                });
                let said = if typed.is_empty() {
                    "—".to_owned()
                } else {
                    typed.clone()
                };
                row.child(
                    div()
                        .pb(px(16.0))
                        .flex()
                        .items_center()
                        .gap(px(24.0))
                        .child(
                            div()
                                .flex_none()
                                .min_w(px(190.0))
                                .child(pan::big(format!("{said} {}", t!("admin:bandwidthUnit")), 40.0)),
                        )
                        .child(div().flex_1().min_w(px(80.0)).child(slider))
                        .child(
                            div()
                                .flex_none()
                                .w(px(92.0))
                                .child(Field::new(field).invalid(self.invalid)),
                        ),
                )
            })
    }
}
