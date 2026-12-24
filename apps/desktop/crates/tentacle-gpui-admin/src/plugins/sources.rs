//! L'onglet « Sources » (`SourcesTab`, `SourceRow`) : la section « Sources des plugins », une ligne
//! par source — bouclier (officielle) ou globe, nom, adresse en chasse fixe, état de la dernière
//! lecture ; « Retirer » (sources tierces, confirmé) et l'interrupteur.
//! « Ajouter une source » ouvre sa feuille (`add_source`).
use std::time::{SystemTime, UNIX_EPOCH};

use gpui::{
    AnyElement, Context, Div, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder, px,
};
use serde_json::Value;
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, tip};
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{Icon, i18n, icon, t};

use super::{PluginsData, PluginsPage, flag, text};
use crate::kit::{self, Tone};
use crate::pan;
use crate::switch::switch;

/// `2026-11-16T09:12:00.000Z` → millisecondes depuis l'époque (UTC) : la lecture `Date.parse` du moteur
/// (`iso_date_ms`), plus de calendrier recopié ici (H-10).
fn iso_ms(iso: &str) -> Option<i64> {
    tentacle_client::iso_date_ms(iso)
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
        let add = Button::new("plugins-add-source", t!("adminPlugins:addSource"))
            .icon(Icon::Plus)
            .size(ButtonSize::Small)
            .variant(ButtonVariant::Solid)
            .on_click(cx.listener(|page, _, window, cx| page.open_add_source(window, cx)));
        let mut rows: Vec<AnyElement> = data
            .sources
            .iter()
            .enumerate()
            .map(|(index, source)| self.source_row(index, source, cx).into_any_element())
            .collect();
        if rows.is_empty() {
            rows.push(pan::hint(t!("adminPlugins:noSources")).py(px(14.0)).into_any_element());
        }
        pan::pan()
            .pb(px(10.0))
            .child(pan::pan_title(
                t!("adminPlugins:sourcesTitle"),
                Some(add.into_any_element()),
            ))
            .child(pan::hint(t!("adminPlugins:sourcesDescription")).max_w(px(640.0)))
            .child(pan::lines(rows))
    }

    fn source_row(&self, index: usize, source: &Value, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let official = flag(source, "official");
        let toggle_key = format!("toggleSource:{}", text(source, "id"));
        let enabled = flag(source, "enabled");
        let glyph_ink = if official { p.accent } else { p.text_secondary };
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
        let glyph = icon(
            if official { Icon::ShieldCheck } else { Icon::Globe },
            px(22.0),
            glyph_ink,
        );
        let body = div()
            .min_w_0()
            .when(!enabled, |body| body.opacity(0.7))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(pan::name(text(source, "name").to_owned()).truncate())
                    .when(official, |line| {
                        line.child(plain_pill(Tone::Brand, t!("adminPlugins:official")))
                    }),
            )
            .child(
                // L'adresse coupée se lit entière au survol.
                div()
                    .id(("source-url", index))
                    .tooltip(tip(text(source, "url").to_owned()))
                    .child(pan::hint(text(source, "url").to_owned()).truncate()),
            )
            .children(status.map(|(dot, ink, said)| {
                div()
                    .mt(px(4.0))
                    .flex()
                    .items_start()
                    .gap(px(7.0))
                    .child(
                        div()
                            .mt(px(6.0))
                            .size(px(7.0))
                            .flex_none()
                            .rounded(theme::RADIUS_PILL)
                            .bg(dot),
                    )
                    .child(pan::hint(said).text_size(px(13.0)).text_color(ink))
            }));
        let gestures = pan::aside()
            .gap(px(12.0))
            .when(!official, |gestures| {
                gestures.child(
                    Button::new(("source-remove", index), t!("adminPlugins:remove"))
                        .size(ButtonSize::Small)
                        .variant(ButtonVariant::Ghost)
                        .disabled(busy)
                        .on_click(cx.listener(move |page, _, _, cx| page.confirm_remove_source(&remove_target, cx))),
                )
            })
            .child(switch(
                ("source-toggle", index),
                enabled,
                busy,
                self.moved.contains(&toggle_key),
                cx.listener(move |page, _, _, cx| page.toggle_source(&toggle_target, cx)),
            ));
        pan::line_with(Some(glyph.into_any_element()), body, Some(gestures.into_any_element()))
    }
}

/// Une étiquette (« Officiel », une source, une catégorie).
pub(crate) fn plain_pill(tone: Tone, label: String) -> Div {
    kit::pill(tone, label, true)
}
