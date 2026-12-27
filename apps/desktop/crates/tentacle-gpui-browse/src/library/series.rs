//! LA SCÈNE DE « SÉRIES » : la série en cours, sa saison en rubans bout à bout — les épisodes vus, celui où
//! l'on en est, le suivant. Rien en cours : une série tirée au sort. C'est le moteur qui la trouve
//! (`library::wall::series_now`).
//! Elle s'efface dès qu'on cherche, qu'on filtre ou qu'on tire un titre au hasard.

use gpui::{AnyElement, App, ClickEvent, Context, Div, Window, div, prelude::*, px, relative};
use tentacle_client::wall::series_now::SeriesNowEpisode;
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant};
use tentacle_gpui_kit::ribbon::{Ribbon, RibbonLook, RibbonSource};
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, arrival, route, t};

use super::LibraryPage;
use super::stage::{Stage, length, stage};

/// Un épisode : son ruban, son nom, où l'on en est. Un clic le lance.
fn segment_view(segment: &SeriesNowEpisode, share: f32) -> impl IntoElement + use<> {
    let p = theme::palette();
    let left = (segment.minutes * (1.0 - segment.seen)).round() as i64;
    let state = if segment.seen >= 1.0 {
        t!("mue:library.seen")
    } else if segment.seen > 0.0 {
        let time = length(left.max(1) * 600_000_000).unwrap_or_default();
        t!("mue:scene.left", time = time)
    } else {
        length((segment.minutes.round() as i64) * 600_000_000).unwrap_or_default()
    };
    let ribbon = Ribbon::new(RibbonSource::new(&segment.id, segment.image.as_deref()))
        .look(RibbonLook::Thick)
        .progress(segment.seen as f32);
    let target = segment.id.clone();
    div()
        .id(gpui::SharedString::from(format!("library.series.{}", segment.id)))
        .w(relative(share))
        .min_w_0()
        .cursor_pointer()
        .on_click(move |_: &ClickEvent, _, cx| {
            cx.stop_propagation();
            route::navigate(format!("/watch/{target}").as_str(), cx);
        })
        .child(ribbon)
        .child(
            div()
                .mt(px(9.0))
                .pr(px(12.0))
                .flex()
                .justify_between()
                .gap(px(10.0))
                .text_size(px(14.0))
                .line_height(px(20.0))
                .font_weight(WEIGHT_SEMIBOLD)
                .child(div().min_w_0().truncate().child(segment.title.clone()))
                .child(div().flex_none().text_color(p.text_tertiary).child(state)),
        )
}

fn season(segments: &[SeriesNowEpisode]) -> Div {
    let whole: f64 = segments.iter().map(|segment| segment.minutes).sum();
    let views = segments
        .iter()
        .map(|segment| segment_view(segment, (segment.minutes / whole.max(1.0)) as f32));
    div().mt(px(18.0)).flex().gap(px(6.0)).children(views)
}

impl LibraryPage {
    /// La scène de la série en cours ; rien dans une bibliothèque de films, ni sous un filtre.
    pub(super) fn series_stage(&self, width: f32, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let now = self.series_shown()?;
        let open = (*now.card).clone();
        let current = now.episodes.iter().find(|segment| segment.current);
        let (resume, watch) = (current.is_some_and(|s| s.seen > 0.0), current.map(|s| s.id.clone()));
        let actions = move |_: &mut Window, _: &mut App| {
            let target = watch?;
            let label = if resume { t!("common:resume") } else { t!("common:play") };
            let play = Button::new("library.series.play", label)
                .variant(ButtonVariant::Play)
                .size(ButtonSize::Large)
                .icon(Icon::PlayFill)
                .on_click(move |_, _, cx| {
                    cx.stop_propagation();
                    route::navigate(format!("/watch/{target}").as_str(), cx);
                });
            Some(div().mt(px(18.0)).flex().child(play).into_any_element())
        };
        let segments = now.episodes.clone();
        let foot =
            move |_: &mut Window, _: &mut App| (!segments.is_empty()).then(|| season(&segments).into_any_element());
        let scene = Stage {
            id: "library.series",
            card: &now.card,
            kicker: None,
            words: now.episodes.is_empty(),
            width,
        };
        let view = stage(&scene, actions, foot, || None, window, cx);
        // Toute la scène ouvre la fiche ; ses boutons et ses épisodes gardent leur clic.
        let whole = div().id("library.series.open").cursor_pointer().child(view);
        let whole = whole.on_click(move |_, _, cx| {
            arrival::hand_over(cx, &open.item.id, open.clone());
            route::navigate(format!("/media/{}", open.item.id).as_str(), cx);
        });
        Some(whole.into_any_element())
    }
}
