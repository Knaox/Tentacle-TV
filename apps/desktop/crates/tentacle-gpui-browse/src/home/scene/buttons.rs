//! LES BOUTONS de la scène : « Reprendre » ou « Lecture » au dégradé du film, « Voir la fiche », puis Ma
//! liste, favori, vu en ronds, et ce que l'appareil et le compte permettent (garder hors ligne, noter). Une
//! recommandation du bandeau : sa fiche d'abord, et « Ne plus me proposer ». À droite, les tirets d'un
//! bandeau que la bande ne montre pas.
use gpui::{App, ClickEvent, Context, Div, SharedString, Window, div, prelude::*, px};
use tentacle_client::{CARD_STATUS_ORDER, CardStatusKind, HeroPlay, keep_button_look};
use tentacle_gpui_kit::cards::frame::Scale;
use tentacle_gpui_kit::cards::keep_mark::{in_flight_dot, keep_glyph};
use tentacle_gpui_kit::cards::shared::{feature_available, offline_offered, rating_identity};
use tentacle_gpui_kit::cards::stars::{HoverHalf, Pick, hover_stars};
use tentacle_gpui_kit::cards::tray::{slot, toggle_glyph, toggle_label_key};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, IconButton};
use tentacle_gpui_kit::{Icon, bench, i18n, t, theme};

use super::Scene;
use super::title::SceneTitle;

type Act = fn(&mut Scene, &mut Context<Scene>);

impl Scene {
    fn on(act: Act, cx: &mut Context<Self>) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
        cx.listener(move |scene, _: &ClickEvent, _, cx| act(scene, cx))
    }

    pub(super) fn buttons(&self, title: &SceneTitle, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let row = div().mt(px(22.0)).flex().flex_wrap().items_center().gap(px(10.0));
        let row = if title.reco_key.is_some() {
            row.child(
                Button::new("scene.details", t!("reco:heroOpenDetail"))
                    .variant(ButtonVariant::Play)
                    .size(ButtonSize::Large)
                    .on_click(Self::on(Self::open_details, cx)),
            )
        } else {
            let label = if title.started() {
                t!("common:resume")
            } else {
                t!("common:play")
            };
            let play = Button::new("scene.play", label)
                .variant(ButtonVariant::Play)
                .size(ButtonSize::Large)
                .icon(Icon::PlayFill)
                .on_click(Self::on(Self::play, cx));
            // La lecture se prépare pendant qu'on vise le bouton.
            let row = row.child(match &title.play {
                HeroPlay::Watch(id) => play.aims(format!("/watch/{id}")),
                HeroPlay::Detail(_) => play,
            });
            // Une série : « Lecture » ouvre déjà sa fiche, où l'épisode se choisit.
            row.when(matches!(title.play, HeroPlay::Watch(_)), |row| {
                row.child(
                    Button::new("scene.details", t!("reco:heroOpenDetail"))
                        .variant(ButtonVariant::OnMedia)
                        .size(ButtonSize::Large)
                        .on_click(Self::on(Self::open_details, cx)),
                )
            })
        };
        let states = self.states_of(title);
        let mut row = row;
        for kind in CARD_STATUS_ORDER {
            row = row.child(self.status(title, kind, states[slot(kind)], cx));
        }
        row = row
            .children(self.offline(title, cx))
            .children(self.stars(title, window, cx));
        if title.reco_key.is_some() {
            row = row.child(
                round("scene.dismiss", Icon::EyeSlash, t!("reco:dismissAction")).on_click(Self::on(Self::dismiss, cx)),
            );
        }
        row
    }

    fn status(&self, title: &SceneTitle, kind: CardStatusKind, active: bool, cx: &mut Context<Self>) -> IconButton {
        let id = title.id.clone();
        round(
            format!("scene.{}", kind.as_str()),
            toggle_glyph(kind, active),
            i18n::tr(toggle_label_key(kind, active)),
        )
        .on(active)
        .on_click(cx.listener(move |scene, _: &ClickEvent, _, cx| scene.toggle(&id, kind, cx)))
    }

    /// « Garder hors ligne », et ce que l'appareil garde déjà ; rien sans le droit du serveur, rien sous une
    /// séance de profil.
    fn offline(&self, title: &SceneTitle, cx: &mut Context<Self>) -> Option<Div> {
        if !offline_offered(cx) {
            return None;
        }
        let keep = keep_button_look(self.shared.read(cx).device_state(&title.id), title.episode());
        let button = round("scene.offline", keep_glyph(keep.done), i18n::tr(keep.label_key))
            .on(keep.on_device)
            .on_click(cx.listener(|scene, _: &ClickEvent, _, cx| scene.keep_offline(cx)));
        let boxed = div().relative().flex_none().child(button);
        Some(boxed.when(keep.in_flight, |boxed| boxed.child(in_flight_dot(Scale(1.0)))))
    }

    /// « Noter » : un rond qui se déplie en cinq étoiles ; la note posée l'allume.
    fn stars(&self, title: &SceneTitle, _: &mut Window, cx: &mut Context<Self>) -> Option<Div> {
        let identity = rating_identity(&title.card).filter(|_| feature_available(cx, "library.personalRating"))?;
        let value = self.shared.read(cx).rating_of(&identity);
        let glyph = if value.is_some() { Icon::StarFill } else { Icon::Star };
        let button = round("scene.rate", glyph, t!("cards:rateTitle"))
            .on(value.is_some())
            .on_click(cx.listener(|scene, _: &ClickEvent, _, cx| {
                scene.rating = !scene.rating;
                cx.notify();
            }));
        let row = div().flex().flex_none().items_center().gap(px(10.0)).child(button);
        if !self.rating {
            return Some(row);
        }
        let scene = cx.entity();
        let hover = |score: u8| -> HoverHalf {
            let scene = scene.clone();
            Box::new(move |hovered: &bool, _: &mut Window, cx: &mut App| {
                let hovered = *hovered;
                scene.update(cx, |scene, cx| {
                    if hovered || scene.star == Some(score) {
                        scene.star = hovered.then_some(score);
                        cx.notify();
                    }
                });
            })
        };
        let pick = |score: u8| -> Pick {
            let scene = scene.clone();
            Box::new(move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
                scene.update(cx, |scene, cx| scene.rate(score, cx));
            })
        };
        let stars = hover_stars("scene", Scale(1.0), 24.0, value, self.star, hover, pick);
        let ground = theme::palette_of(theme::ThemeMode::Dark).surface_1;
        Some(
            row.child(
                div()
                    .relative()
                    .children(bench::probe("scene.stars"))
                    .flex()
                    .items_center()
                    .h(px(52.0))
                    .px(px(18.0))
                    .rounded(theme::RADIUS_PILL)
                    .bg(gpui::Rgba { a: 0.72, ..ground })
                    .child(stars),
            ),
        )
    }

    /// Les tirets du bandeau quand la bande montre autre chose : où l'on en est, et un clic y mène.
    pub(super) fn dashes(&self, cx: &mut Context<Self>) -> Option<Div> {
        if !self.titles.turns_apart() {
            return None;
        }
        let p = theme::palette();
        let shown = self.shown.clone();
        let dashes = self.titles.turning.iter().enumerate().map(|(index, title)| {
            let on = shown.as_ref() == Some(&title.id);
            let id = title.id.clone();
            let name = SharedString::from(format!("scene.dash.{index}"));
            let ink = if on { p.text_primary } else { p.fill_strong };
            div()
                .id(name.clone())
                .relative()
                .children(bench::probe(name))
                .flex()
                .items_center()
                .h(px(24.0))
                .px(px(3.0))
                .cursor_pointer()
                .on_click(cx.listener(move |scene, _: &ClickEvent, _, cx| {
                    scene.chosen = true;
                    scene.show(&id, cx);
                }))
                .child(
                    div()
                        .h(px(4.0))
                        .w(px(if on { 28.0 } else { 10.0 }))
                        .rounded(px(2.0))
                        .bg(ink),
                )
        });
        Some(
            div()
                .absolute()
                .right_0()
                .bottom_0()
                .flex()
                .items_center()
                .children(dashes),
        )
    }
}

fn round(id: impl Into<SharedString>, glyph: Icon, label: String) -> IconButton {
    IconButton::new(id.into(), glyph)
        .variant(ButtonVariant::OnMedia)
        .size(ButtonSize::Large)
        .title(label)
}
