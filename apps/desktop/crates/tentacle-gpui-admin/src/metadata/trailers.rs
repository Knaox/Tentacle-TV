//! La carte des bandes-annonces (`TrailersCard`) : la ligne AlloCiné (`SettingToggleRow`, grisée
//! avec son explication si la langue du serveur ne lui convient pas), puis l'état des sources —
//! normal, ou en pause jusqu'à une heure et pourquoi. Absente face à un serveur sans `trailers.catalog`.
use gpui::{Context, Div, FontWeight, ParentElement, Styled, div, prelude::FluentBuilder, px};
use tentacle_client::{AdminTrailerSource, AdminTrailersView};
use tentacle_gpui_kit::{t, theme};

use super::MetadataPage;
use crate::kit::{self, Tone};
use crate::switch::switch;

/// « en pause jusqu'à HH:MM (raison) », à l'heure de l'appareil.
fn source_label(source: &AdminTrailerSource) -> String {
    if !source.paused {
        return t!("adminMetadata:trailersSourceNormal");
    }
    let time = source
        .until
        .map(|ms| {
            let local = ms.div_euclid(60_000) + i64::from(tentacle_gpui_kit::device::tz_offset_minutes());
            let minutes = local.rem_euclid(24 * 60);
            format!("{:02}:{:02}", minutes / 60, minutes % 60)
        })
        .unwrap_or_default();
    let reason = source
        .reason
        .as_deref()
        .map(|reason| t!(&format!("adminMetadata:trailersReason_{reason}")))
        .unwrap_or_default();
    format!("{} ({reason})", t!("adminMetadata:trailersSourcePaused", time = time))
}

impl MetadataPage {
    pub(super) fn trailers_card(&self, view: &AdminTrailersView, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let hint = if view.allocine_available {
            t!("adminMetadata:trailersAllocineHint")
        } else {
            match &view.language_name {
                Some(language) => t!("adminMetadata:trailersAllocineUnavailable", language = language.clone()),
                None => t!("adminMetadata:trailersAllocineUnknownLanguage"),
            }
        };
        let on = view.allocine && view.allocine_available;
        let disabled = !view.allocine_available || self.busy == Some("allocine");
        let toggle = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(16.0))
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .child(
                        div()
                            .text_size(px(15.0))
                            .line_height(px(22.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(p.text_primary)
                            .child(t!("adminMetadata:trailersAllocine")),
                    )
                    .child(
                        div()
                            .mt(px(2.0))
                            .text_size(px(13.0))
                            .line_height(px(20.0))
                            .text_color(p.text_tertiary)
                            .child(hint),
                    ),
            )
            .child(switch(
                "allocine-switch",
                on,
                disabled,
                self.allocine_moved,
                cx.listener(move |page, _, _, cx| page.set_allocine(!on, cx)),
            ));
        let mut sources = div().flex().flex_col().gap(px(8.0));
        for source in &view.sources {
            sources = sources.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(12.0))
                    .child(
                        div()
                            .text_size(px(14.0))
                            .text_color(p.text_primary)
                            .child(source.label.clone()),
                    )
                    .child(kit::pill(
                        if source.paused { Tone::Warning } else { Tone::Success },
                        source_label(source),
                        true,
                    )),
            );
        }
        let any_paused = view.sources.iter().any(|source| source.paused);
        let body = div()
            .flex()
            .flex_col()
            .gap(px(20.0))
            .child(toggle)
            .child(
                div()
                    .child(kit::eyebrow(t!("adminMetadata:trailersSources")).mb(px(8.0)))
                    .child(sources)
                    .when(any_paused, |block| {
                        block.child(
                            div()
                                .mt(px(8.0))
                                .text_size(px(12.0))
                                .text_color(p.text_tertiary)
                                .child(t!("adminMetadata:trailersPausedHint")),
                        )
                    }),
            )
            .when(self.allocine_failed, |body| {
                body.child(kit::notice(Tone::Error, None, t!("adminMetadata:saveFailed")))
            });
        kit::scoped_section(
            t!("adminMetadata:trailersTitle"),
            Some(t!("adminMetadata:trailersDescription")),
            Vec::new(),
            body,
        )
    }
}
