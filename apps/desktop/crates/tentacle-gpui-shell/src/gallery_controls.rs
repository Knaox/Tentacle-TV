//! La galerie du kit, les CONTRÔLES de formulaire : interrupteur, segmenté, sélecteur, champ à loupe,
//! zone de texte, et la feuille latérale (demandés par `ensemble`, 16/11).
use gpui::{App, Context, Entity, IntoElement, Render, SharedString, Subscription, Window, div, prelude::*, px};
use tentacle_gpui_kit::components::{
    Button, ButtonSize, ButtonVariant, CheckRow, InputEvent, InputState, SearchField, Segmented, Select, Switch,
    TextArea, TextAreaState, check, check_over_image, float_bar, link_field, modal, radio,
};
use tentacle_gpui_kit::theme;

pub struct ControlsSample {
    on: bool,
    segment: SharedString,
    sort: SharedString,
    query: Entity<InputState>,
    message: Entity<TextAreaState>,
    _query: Subscription,
}

impl ControlsSample {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let query = cx.new(|cx| InputState::new(window, cx).placeholder("Rechercher un compte"));
        let _query = cx.subscribe(&query, |_, _, _: &InputEvent, cx| cx.notify());
        Self {
            on: true,
            segment: "all".into(),
            sort: "recent".into(),
            query,
            message: cx.new(|cx| {
                TextAreaState::new(window, cx)
                    .placeholder("Décrivez le problème")
                    .auto_grow(3, 8)
            }),
            _query,
        }
    }
}

/// La feuille latérale d'essai.
struct SampleSide;

impl Render for SampleSide {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        div()
            .p(px(24.0))
            .flex()
            .flex_col()
            .gap(px(12.0))
            .child(
                div()
                    .text_size(px(20.0))
                    .font_weight(theme::WEIGHT_SEMIBOLD)
                    .child("Nouveau ticket"),
            )
            .child(
                div()
                    .text_size(px(14.0))
                    .text_color(p.text_secondary)
                    .child("Une feuille latérale : 520 de large, toute la hauteur, Échap ou le voile la ferment."),
            )
            .child(
                Button::new("side-close", "Fermer")
                    .variant(ButtonVariant::Solid)
                    .on_click(|_, _, cx| modal::close(cx)),
            )
    }
}

fn line(label: &'static str, control: impl IntoElement) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap(px(16.0))
        .child(
            div()
                .w(px(140.0))
                .text_size(px(13.0))
                .text_color(theme::palette().text_tertiary)
                .child(label),
        )
        .child(control)
}

impl Render for ControlsSample {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let me = cx.weak_entity();
        let (switch_me, segment_me, sort_me) = (me.clone(), me.clone(), me);
        let count = (!self.query.read(cx).value().trim().is_empty()).then_some(12);
        div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .child(line(
                "Interrupteur",
                div()
                    .flex()
                    .gap(px(12.0))
                    .child(
                        Switch::new("gallery-switch", self.on).on_change(move |on, _, cx: &mut App| {
                            switch_me
                                .update(cx, |sample, cx| {
                                    sample.on = on;
                                    cx.notify();
                                })
                                .ok();
                        }),
                    )
                    .child(Switch::new("gallery-switch-off", false).disabled(true)),
            ))
            .child(line(
                "Segmenté",
                Segmented::new("gallery-segmented")
                    .option("all", "Tous")
                    .option("admins", "Administrateurs")
                    .option("guests", "Invités")
                    .selected(self.segment.clone())
                    .on_select(move |key, _, cx| {
                        let key = SharedString::from(key.to_owned());
                        segment_me
                            .update(cx, |sample, cx| {
                                sample.segment = key;
                                cx.notify();
                            })
                            .ok();
                    }),
            ))
            .child(line(
                "Sélecteur",
                div().w(px(240.0)).child(
                    Select::new("gallery-select", self.sort.clone())
                        .option("recent", "Les plus récents")
                        .option("name", "Nom")
                        .option("activity", "Dernière activité")
                        .on_select(move |key, _, cx| {
                            let key = SharedString::from(key.to_owned());
                            sort_me
                                .update(cx, |sample, cx| {
                                    sample.sort = key;
                                    cx.notify();
                                })
                                .ok();
                        }),
                ),
            ))
            .child(line(
                "Champ à loupe",
                div()
                    .w(px(320.0))
                    .child(SearchField::new(&self.query).result_count(count)),
            ))
            .child(line(
                "Zone de texte",
                div().w(px(420.0)).child(TextArea::new(&self.message)),
            ))
            .child(line(
                "Cases",
                div()
                    .w(px(420.0))
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .flex()
                            .gap(px(14.0))
                            .children([false, true].map(check))
                            .children([false, true].map(radio))
                            .children([false, true].map(check_over_image)),
                    )
                    .child(CheckRow::new("gallery-check-a", "Films", true).detail(Some("24 titres")))
                    .child(
                        CheckRow::new("gallery-check-b", "Toutes les bibliothèques", false)
                            .hint("Celles qui viendront comprises."),
                    )
                    .child(CheckRow::new("gallery-check-c", "Une seule", true).round())
                    .child(CheckRow::new("gallery-check-d", "Éteinte", false).disabled(true)),
            ))
            .child(line(
                "Lien à copier",
                div().w(px(480.0)).child(link_field(
                    "gallery-link",
                    "https://tentacle.example/share/7f3a",
                    false,
                    |_, _, _| {},
                )),
            ))
            .child(line(
                "Barre qui flotte",
                float_bar::bar("gallery-float-bar")
                    .child(float_bar::count("3 sélectionnés"))
                    .child(
                        float_bar::gestures()
                            .child(Button::new("gallery-bar-a", "Annuler").size(ButtonSize::Small))
                            .child(float_bar::rule())
                            .child(
                                Button::new("gallery-bar-b", "Retirer (3)")
                                    .variant(ButtonVariant::Danger)
                                    .size(ButtonSize::Small),
                            ),
                    ),
            ))
            .child(line(
                "Feuille latérale",
                Button::new("gallery-side-sheet", "Ouvrir la feuille latérale")
                    .on_click(|_, _, cx| modal::open_side(cx, 520.0, |_, cx| cx.new(|_| SampleSide).into())),
            ))
    }
}
