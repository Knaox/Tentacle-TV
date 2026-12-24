//! LA SCÈNE « au hasard » (`pick.rs`) : le titre proposé, ses gestes, et la façon dont l'un chasse l'autre.
use gpui::{AnyElement, App, ClickEvent, Context, WeakEntity, Window, div, prelude::*, px};
use tentacle_client::CardModel;
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, IconButton};
use tentacle_gpui_kit::motion::mover::{Go, Pose, mover};
use tentacle_gpui_kit::motion::spring::VOYAGE;
use tentacle_gpui_kit::motion::swap::Turn;
use tentacle_gpui_kit::{Icon, arrival, route, t};

use super::LibraryPage;
use super::stage::{Stage, stage};
use crate::lists::play_title;

pub(super) struct PickStage {
    pub shown: Option<AnyElement>,
    pub leaving: Option<AnyElement>,
}

/// Une carte qu'on bat : la proposée part à gauche en se fondant, la suivante arrive par-dessus, de la droite ; la
/// première descend de la tête de la page.
const SHUFFLE: Turn = Turn {
    enters: Pose {
        x: 150.0,
        ..Pose::born(0.94)
    },
    leaves: Pose {
        x: -120.0,
        ..Pose::born(0.9)
    },
    how: Go::with(VOYAGE),
    born: Pose {
        y: -34.0,
        ..Pose::born(0.95)
    },
};

impl LibraryPage {
    /// La scène du titre proposé, et celle d'avant, le temps qu'elle s'en aille (à poser dessous, hors du fil).
    pub(super) fn pick_stage(&mut self, width: f32, window: &mut Window, cx: &mut Context<Self>) -> PickStage {
        let shown = self.pick.card.clone();
        let now = shown.as_ref().map(|card| (card.item.id.as_str(), card.clone()));
        self.pick.swap.follow(now, SHUFFLE, window, cx);
        let leaving = (self.pick.swap.ghost())
            .map(|(key, old)| mover(key, Self::pick_scene(old, width, None, window, cx)).into_any_element());
        let shown = shown.map(|card| {
            let page = cx.entity().downgrade();
            mover(
                self.pick.swap.key(),
                Self::pick_scene(&card, width, Some(page), window, cx),
            )
            .into_any_element()
        });
        PickStage { shown, leaving }
    }

    /// La scène de ce titre ; sans `page`, son image seule, le temps de s'en aller : aucun geste n'y répond.
    fn pick_scene(
        card: &CardModel,
        width: f32,
        page: Option<WeakEntity<Self>>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let live = page.is_some();
        let act = move |run: fn(&mut Self, &mut Context<Self>)| {
            let page = page.clone();
            move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
                if let Some(page) = &page {
                    let _ = page.update(cx, run);
                }
            }
        };
        let (another, close) = (act(Self::pick_one), act(Self::close_pick));
        let (play, open) = (card.clone(), card.clone());
        let label = if card.progress_percent >= 1.0 {
            t!("common:resume")
        } else {
            t!("common:play")
        };
        let actions = move |_: &mut Window, _: &mut App| {
            let row = div()
                .mt(px(20.0))
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(10.0))
                .child(
                    Button::new("library.pick.play", label)
                        .variant(ButtonVariant::Play)
                        .size(ButtonSize::Large)
                        .icon(Icon::PlayFill)
                        .on_click(move |_, _, cx| play_title(&play, cx)),
                )
                .child(
                    Button::new("library.pick.open", t!("reco:heroOpenDetail"))
                        .variant(ButtonVariant::OnMedia)
                        .size(ButtonSize::Large)
                        .on_click(move |_, _, cx| {
                            arrival::hand_over(cx, &open.item.id, open.clone());
                            route::navigate(format!("/media/{}", open.item.id).as_str(), cx);
                        }),
                )
                .child(
                    Button::new("library.pick.another", t!("mue:library.another"))
                        .variant(ButtonVariant::OnMedia)
                        .size(ButtonSize::Large)
                        .icon(Icon::Shuffle)
                        .on_click(another),
                );
            Some(row.into_any_element())
        };
        let corner = move || {
            let close = IconButton::new("library.pick.close", Icon::X)
                .variant(ButtonVariant::OnMedia)
                .title(t!("common:close"))
                .on_click(close);
            Some(close.into_any_element())
        };
        let scene = Stage {
            id: "library.pick",
            card,
            kicker: Some(t!("mue:library.pickKicker")),
            words: true,
            width,
        };
        let scene = stage(&scene, actions, |_, _| None, corner, window, cx);
        // Celle qui part est dessous : elle ne sent plus le pointeur.
        div()
            .when(live, |scene| scene.occlude())
            .child(scene)
            .into_any_element()
    }
}
