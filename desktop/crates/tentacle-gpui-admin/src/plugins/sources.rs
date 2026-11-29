//! L'onglet « Sources » (`SourcesTab`, `SourceRow`) : la section « Sources des plugins », une ligne
//! par source — bouclier (officielle) ou globe, nom, adresse en chasse fixe, état de la dernière
//! lecture ; « Retirer » (sources tierces, confirmé) et l'interrupteur.
//! « Ajouter une source » ouvre sa feuille (`add_source`).
use std::time::{SystemTime, UNIX_EPOCH};

use gpui::{Context, Div, FontWeight, ParentElement, Styled, div, prelude::FluentBuilder, px};
use serde_json::Value;
use tentacle_gpui_kit::components::{Button, ButtonVariant};
use tentacle_gpui_kit::theme::{self, TextScaleExt};
use tentacle_gpui_kit::{Icon, i18n, icon, t};

use super::{PluginsData, PluginsPage, flag, text};
use crate::kit::{self, Tone};
use crate::switch::switch;

/// `2026-11-16T09:12:00.000Z` → millisecondes depuis l'époque (UTC).
fn iso_ms(iso: &str) -> Option<i64> {
    let number = |range: std::ops::Range<usize>| iso.get(range)?.parse::<i64>().ok();
    let (year, month, day) = (number(0..4)?, number(5..7)?, number(8..10)?);
    let (hour, minute, second) = (number(11..13)?, number(14..16)?, number(17..19).unwrap_or(0));
    let (y, m) = if month <= 2 {
        (year - 1, month + 9)
    } else {
        (year, month - 3)
    };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * m + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    Some(((days * 24 + hour) * 60 + minute) * 60_000 + second * 1000)
}

/// `Intl.RelativeTimeFormat(…, { numeric: "auto" })` : « il y a 23 minutes », « hier ».
fn relative(iso: &str) -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as i64)
        .unwrap_or(0);
    let Some(at) = iso_ms(iso) else {
        return String::new();
    };
    let minutes = ((now - at) / 60_000).max(0);
    let french = i18n::current_lang() == i18n::Lang::Fr;
    let (count, unit_fr, unit_en) = match minutes {
        0 => return if french { "maintenant".into() } else { "now".into() },
        1..=59 => (minutes, "minute", "minute"),
        60..=1439 => (minutes / 60, "heure", "hour"),
        _ => (minutes / 1440, "jour", "day"),
    };
    if unit_en == "day" && count == 1 {
        return if french { "hier".into() } else { "yesterday".into() };
    }
    let plural = if count > 1 { "s" } else { "" };
    if french {
        format!("il y a {count} {unit_fr}{plural}")
    } else {
        format!("{count} {unit_en}{plural} ago")
    }
}

impl PluginsPage {
    pub(super) fn sources_tab(&self, data: &PluginsData, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let add = Button::new("plugins-add-source", t!("adminPlugins:addSource"))
            .icon(Icon::Plus)
            .variant(ButtonVariant::Accent)
            .on_click(cx.listener(|page, _, window, cx| page.open_add_source(window, cx)));
        let mut section = kit::section(None, None, true).child(
            div()
                .px(px(20.0))
                .pt(px(20.0))
                .flex()
                .items_start()
                .justify_between()
                .gap(px(16.0))
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap(px(8.0))
                                .child(
                                    div()
                                        .text_scale(theme::HEADING_3)
                                        .text_color(p.text_primary)
                                        .child(t!("adminPlugins:sourcesTitle")),
                                )
                                .child(kit::server_scope()),
                        )
                        .child(
                            div()
                                .mt(px(4.0))
                                .max_w(px(620.0))
                                .text_size(px(14.0))
                                .line_height(px(22.75))
                                .text_color(p.text_secondary)
                                .child(t!("adminPlugins:sourcesDescription")),
                        ),
                )
                .child(add),
        );
        let mut rows = div().mt(px(16.0)).border_t_1().border_color(p.border_subtle);
        if data.sources.is_empty() {
            rows = rows.child(
                div()
                    .px(px(20.0))
                    .py(px(16.0))
                    .text_size(px(14.0))
                    .text_color(p.text_tertiary)
                    .child(t!("adminPlugins:noSources")),
            );
        }
        for (index, source) in data.sources.iter().enumerate() {
            rows = rows.child(self.source_row(index, source, cx));
        }
        section = section.child(rows);
        section
    }

    fn source_row(&self, index: usize, source: &Value, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let official = flag(source, "official");
        let toggle_key = format!("toggleSource:{}", text(source, "id"));
        let enabled = flag(source, "enabled");
        let (fill, ink) = if official {
            (p.accent_soft, p.accent)
        } else {
            (p.fill_soft, p.text_secondary)
        };
        let registry = source.get("registry").filter(|registry| registry.is_object());
        // L'état de la dernière lecture (`SourceStatus`) : rien tant que le registre n'a pas été lu.
        let status = if enabled && registry.is_none() {
            None
        } else if let (true, Some(registry)) = (enabled, registry) {
            let error = text(registry, "error");
            if error.is_empty() {
                let count = registry.get("pluginCount").and_then(Value::as_u64).unwrap_or(0);
                Some((
                    p.status_success,
                    p.text_secondary,
                    format!(
                        "{} · {}",
                        t!("adminPlugins:sourcePublishes", count = count),
                        t!(
                            "adminPlugins:sourceReadAgo",
                            ago = relative(text(registry, "checkedAt"))
                        )
                    ),
                ))
            } else {
                let mut said = t!("adminPlugins:sourceUnreachable", error = error.to_owned());
                let fetched = text(registry, "fetchedAt");
                if !fetched.is_empty() {
                    said = format!(
                        "{said} · {}",
                        t!("adminPlugins:sourceLastGood", ago = relative(fetched))
                    );
                }
                Some((p.status_error, p.status_error_fg, said))
            }
        } else {
            Some((p.text_quaternary, p.text_tertiary, t!("adminPlugins:sourceDisabled")))
        };
        let toggle_target = source.clone();
        let remove_target = source.clone();
        let busy = self.busy.is_some();
        div()
            .px(px(20.0))
            .py(px(16.0))
            .flex()
            .items_center()
            .gap(px(16.0))
            .child(
                div()
                    .size(px(40.0))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(theme::RADIUS_MD)
                    .bg(fill)
                    .when(!enabled, |badge| badge.opacity(0.6))
                    .child(icon(
                        if official { Icon::ShieldCheck } else { Icon::Globe },
                        px(20.0),
                        ink,
                    )),
            )
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(14.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.text_primary)
                                    .child(text(source, "name").to_owned()),
                            )
                            .when(official, |line| {
                                line.child(plain_pill(Tone::Brand, t!("adminPlugins:official")))
                            }),
                    )
                    .child(
                        div()
                            .mt(px(2.0))
                            .truncate()
                            .font_family(tentacle_gpui_kit::theme::FONT_MONO)
                            .text_size(px(12.0))
                            .text_color(p.text_tertiary)
                            .child(text(source, "url").to_owned()),
                    )
                    .children(status.map(|(dot, ink, said)| {
                        div()
                            .mt(px(6.0))
                            .flex()
                            .items_start()
                            .gap(px(6.0))
                            .text_size(px(12.0))
                            .child(
                                div()
                                    .mt(px(4.0))
                                    .size(px(6.0))
                                    .flex_none()
                                    .rounded(theme::RADIUS_PILL)
                                    .bg(dot),
                            )
                            .child(div().text_color(ink).child(said))
                    })),
            )
            .child(
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .gap(px(12.0))
                    .when(!official, |actions| {
                        actions.child(
                            Button::new(("source-remove", index), t!("adminPlugins:remove"))
                                .variant(ButtonVariant::Ghost)
                                .icon(Icon::Trash)
                                .disabled(busy)
                                .on_click(
                                    cx.listener(move |page, _, _, cx| page.confirm_remove_source(&remove_target, cx)),
                                ),
                        )
                    })
                    .child(switch(
                        ("source-toggle", index),
                        enabled,
                        busy,
                        self.moved.contains(&toggle_key),
                        cx.listener(move |page, _, _, cx| page.toggle_source(&toggle_target, cx)),
                    )),
            )
    }
}

/// `StatusPill size="sm" dot={false}` : une pastille SANS point (« Officiel », une source, une catégorie).
pub(crate) fn plain_pill(tone: Tone, label: String) -> Div {
    let (fill, ink, _) = kit::tone_colors(tone);
    div()
        .h(px(24.0))
        .px(px(8.0))
        .flex()
        .items_center()
        .rounded(theme::RADIUS_PILL)
        .bg(fill)
        .text_size(px(11.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(ink)
        .child(label)
}
