//! LES SAISONS au-dessus du rayon, et leurs gestes. Leur dessin : `chrome/season_strip`.

use gpui::{Context, Div, InteractiveElement, ParentElement, StatefulInteractiveElement, Styled, Window, div, px};
use tentacle_client::PlaybackEpisodesPanel;
use tentacle_gpui_kit::{motion, t, theme};

use super::PlayerStage;
use crate::chrome::season_strip::{ARROWS, arrows, rule, season_tab, strip};
use crate::chrome::shelf::HEAD;
use crate::chrome::tokens::{INLINE, fg, fg_3};

impl PlayerStage {
    /// Les saisons, le trait sous celle qu'on montre, leurs flèches quand elles débordent.
    pub(super) fn season_band(
        &mut self,
        loaded: &PlaybackEpisodesPanel,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let shown = self.episodes.shown().map(str::to_owned);
        let mut names = strip("player-seasons", &self.episodes.band);
        for season in &loaded.seasons {
            let id = season.id.clone();
            let selected = shown.as_deref() == Some(id.as_str());
            names = names.child(
                season_tab(season, selected, window, cx)
                    .on_click(cx.listener(move |stage, _, _, cx| stage.choose_season(id.clone(), cx))),
            );
        }
        let rank = loaded
            .seasons
            .iter()
            .position(|season| Some(&season.id) == shown.as_ref());
        let band = self.episodes.band.clone();
        let line = rank.and_then(|rank| rule(&mut self.episodes.rule, &band, rank, window));
        let (level, track) = motion::hover(
            "player-seasons.hover",
            (theme::DURATION_HOVER, theme::DURATION_HOVER),
            theme::ease_css(),
            window,
            cx,
        );
        let places = (-f32::from(band.offset().x), f32::from(band.max_offset().x));
        let go = |left: bool| -> crate::chrome::season_strip::Click {
            let band = band.clone();
            Box::new(move |_, window, _| {
                let step = band.bounds().size.width * 0.85;
                let at = -band.offset().x + if left { -step } else { step };
                let at = at.max(px(0.0)).min(band.max_offset().x);
                band.set_offset(gpui::point(-at, band.offset().y));
                window.refresh();
            })
        };
        let sides = arrows(
            ("player-seasons-left", "player-seasons-right"),
            ARROWS.1,
            places,
            level,
            window,
            cx,
            go,
        );
        div().h(px(HEAD)).child(
            div()
                .id("player-seasons-zone")
                .relative()
                .size_full()
                .overflow_hidden()
                .on_hover(track)
                .child(names)
                .children(line)
                .children(sides),
        )
    }
}

/// La ligne du haut quand il n'y a pas de saison à choisir.
pub(super) fn title(name: Option<String>) -> Div {
    div()
        .h(px(HEAD))
        .pl(INLINE)
        .flex()
        .items_center()
        .text_size(px(15.0))
        .line_height(px(20.0))
        .font_weight(theme::WEIGHT_650)
        .text_color(fg())
        .child(name.unwrap_or_else(|| t!("player:panels.episodesTitle")))
}

/// Un mot à la place des cartes.
pub(super) fn note(text: String) -> Div {
    div()
        .pl(INLINE)
        .text_size(px(15.0))
        .line_height(px(22.0))
        .text_color(fg_3())
        .child(text)
}
