//! Le rendu de l'import — `ImportForm.tsx` (le champ, ce qu'Octave a compris sous lui, ce qui entrera),
//! `ImportProgress.tsx` (l'étape et sa barre), `ImportResult.tsx` (« … est prête », combien de titres, ceux qui
//! manquent et pourquoi, « Ouvrir la playlist ») et l'échec, avec ses mots (`failure.*`).

use gpui::{AnyElement, Context, IntoElement, Render, Window, div, prelude::*, px, relative};
use serde_json::Value;
use tentacle_gpui_kit::components::{Button, ButtonVariant, TextArea, modal};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::theme::{self, WEIGHT_MEDIUM};
use tentacle_gpui_kit::{route, t};

use super::import_playlist::ImportPlaylist;
use super::import_playlist_parts::{buttons, close_button, heading, hint, line};
use crate::paths;

impl ImportPlaylist {
    fn form(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let p = theme::palette();
        let (text, tone) = hint(&self.pasted);
        let ready = self.ready_input().is_some() && !self.starting;
        let tabs = self.tabs(cx);
        let spaced = tabs.is_some();
        let mut out = vec![heading(t!("musicImport:title"))];
        out.extend(tabs);
        out.extend([
            div()
                .when(spaced, |intro| intro.mt_4())
                .when(!spaced, |intro| intro.mt_1())
                .child(line(t!("musicImport:intro"), p.text_secondary))
                .into_any_element(),
            div()
                .mt_4()
                .child(TextArea::new(&self.input).label(t!("musicImport:fieldLabel")))
                .into_any_element(),
            div().mt_2().min_h(px(24.0)).child(line(text, tone)).into_any_element(),
            div()
                .mt_1()
                .text_xs()
                .text_color(p.text_tertiary)
                .child(t!("musicImport:libraryOnly"))
                .into_any_element(),
            buttons(vec![
                Button::new("octave-import-cancel", t!("musicImport:cancel"))
                    .variant(ButtonVariant::Ghost)
                    .on_click(|_, _, cx| modal::close(cx))
                    .into_any_element(),
                Button::new("octave-import-start", t!("musicImport:start"))
                    .variant(ButtonVariant::Solid)
                    .disabled(!ready)
                    .on_click(cx.listener(|view, _, _, cx| view.start(cx)))
                    .into_any_element(),
            ]),
        ]);
        out
    }

    fn progress(&self, state: &Value) -> Vec<AnyElement> {
        let p = theme::palette();
        let oc = crate::theme::palette();
        let phase = state["phase"].as_str().unwrap_or("reading");
        let fraction = state["fraction"].as_f64().unwrap_or(0.0).clamp(0.0, 1.0) as f32;
        let found = state["found"].as_i64().unwrap_or(0);
        vec![
            heading(t!("musicImport:title")),
            div()
                .mt_4()
                .child(line(t!(&format!("musicImport:step.{phase}")), p.text_primary))
                .into_any_element(),
            div()
                .mt_3()
                .h(px(6.0))
                .w_full()
                .rounded_full()
                .bg(p.fill_soft)
                .child(div().h_full().w(relative(fraction)).rounded_full().bg(oc.accent))
                .into_any_element(),
            div()
                .mt_2()
                .text_xs()
                .text_color(p.text_tertiary)
                .when(phase == "matching", |row| {
                    row.child(t!("musicImport:foundSoFar", count = found))
                })
                // L'extension prend les absents : où elle en est (« 3 sur 12 »).
                .when(phase == "outside", |row| {
                    let outside = &state["outside"];
                    let (done, total) = (
                        outside["processed"].as_i64().unwrap_or(0),
                        outside["total"].as_i64().unwrap_or(0),
                    );
                    row.child(t!("musicImport:progress", done = done, total = total))
                })
                .into_any_element(),
            buttons(vec![
                Button::new("octave-import-hide", t!("musicImport:hide"))
                    .variant(ButtonVariant::Soft)
                    .on_click(|_, _, cx| modal::close(cx))
                    .into_any_element(),
            ]),
        ]
    }

    fn failed(&self, state: &Value, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let p = theme::palette();
        let failure = state["failure"].as_str().unwrap_or("failed");
        vec![
            heading(t!("musicImport:title")),
            div()
                .mt_4()
                .flex()
                .items_start()
                .gap_2()
                .child(icon(Icon::WarningCircle, px(18.0), p.status_error_fg))
                .child(line(t!(&format!("musicImport:failure.{failure}")), p.text_primary))
                .into_any_element(),
            buttons(vec![
                close_button(),
                Button::new("octave-import-retry", t!("musicImport:retry"))
                    .variant(ButtonVariant::Solid)
                    .on_click(cx.listener(|view, _, window, cx| view.reset(false, window, cx)))
                    .into_any_element(),
            ]),
        ]
    }

    fn done(&self, state: &Value, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let p = theme::palette();
        let report = &state["report"];
        let (kept, total) = (
            report["kept"].as_i64().unwrap_or(0),
            report["total"].as_i64().unwrap_or(0),
        );
        let playlist = report["playlistId"].as_str().unwrap_or_default().to_owned();
        let name = report["name"].as_str().unwrap_or_default().to_owned();
        let mut out = vec![
            heading(t!("musicImport:doneTitle", name = name)),
            div()
                .mt_3()
                .child(line(
                    t!("musicImport:report.kept", count = total, kept = kept),
                    p.text_primary,
                ))
                .into_any_element(),
        ];
        // Ce qui est entré : déjà dans la bibliothèque, vos imports, en cloud (`report.parts`).
        for part in report["parts"].as_array().into_iter().flatten() {
            let (name, count) = (
                part["part"].as_str().unwrap_or_default(),
                part["count"].as_i64().unwrap_or(0),
            );
            let label = t!(&format!("musicImport:report.part.{name}"), count = count);
            out.push(div().mt_1().child(line(label, p.text_secondary)).into_any_element());
        }
        if report["outsideRefused"] == true {
            out.push(
                div()
                    .mt_2()
                    .child(line(t!("musicImport:outsideRefused"), p.status_warning_fg))
                    .into_any_element(),
            );
        }
        if report["truncated"] == true {
            out.push(
                div()
                    .mt_2()
                    .child(line(t!("musicImport:truncated"), p.status_warning_fg))
                    .into_any_element(),
            );
        }
        for reason in report["reasons"].as_array().into_iter().flatten() {
            let label = t!(&format!(
                "musicImport:report.reason.{}",
                reason["reason"].as_str().unwrap_or("notFound")
            ));
            let count = reason["count"].as_u64().unwrap_or(0);
            out.push(
                div()
                    .mt_1()
                    .text_size(px(13.0))
                    .text_color(p.text_secondary)
                    .child(format!("{label} · {count}"))
                    .into_any_element(),
            );
        }
        let listed: Vec<&Value> = report["listed"].as_array().into_iter().flatten().collect();
        if !listed.is_empty() {
            let open = self.report_open;
            out.push(
                div()
                    .id("octave-import-report-toggle")
                    .mt_3()
                    .text_sm()
                    .font_weight(WEIGHT_MEDIUM)
                    .text_color(p.text_secondary)
                    .cursor_pointer()
                    .hover(move |style| style.text_color(p.text_primary))
                    .child(t!(if open {
                        "musicImport:report.hide"
                    } else {
                        "musicImport:report.show"
                    }))
                    .on_click(cx.listener(|view, _, _, cx| {
                        view.report_open = !view.report_open;
                        cx.notify();
                    }))
                    .into_any_element(),
            );
            if open {
                let rows = listed.iter().map(|missing| {
                    let artists: Vec<&str> = missing["artists"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_str)
                        .collect();
                    let reason = t!(&format!(
                        "musicImport:report.reason.{}",
                        missing["reason"].as_str().unwrap_or("notFound")
                    ));
                    div()
                        .py_1()
                        .text_size(px(13.0))
                        .text_color(p.text_tertiary)
                        .child(format!(
                            "{} — {} · {reason}",
                            artists.join(", "),
                            missing["title"].as_str().unwrap_or_default()
                        ))
                });
                let more = report["unlisted"].as_u64().unwrap_or(0);
                out.push(
                    div()
                        .id("octave-import-report")
                        .mt_2()
                        .max_h(px(200.0))
                        .overflow_y_scroll()
                        .children(rows)
                        .when(more > 0, |list| {
                            list.child(line(t!("musicImport:report.more", count = more), p.text_tertiary))
                        })
                        .into_any_element(),
                );
            }
        }
        out.push(buttons(vec![
            Button::new("octave-import-another", t!("musicImport:another"))
                .variant(ButtonVariant::Ghost)
                .on_click(cx.listener(|view, _, window, cx| view.reset(true, window, cx)))
                .into_any_element(),
            Button::new("octave-import-open", t!("musicImport:open"))
                .variant(ButtonVariant::Solid)
                .on_click(move |_, _, cx| {
                    modal::close(cx);
                    route::navigate(paths::playlist(&playlist).as_str(), cx);
                })
                .into_any_element(),
        ]));
        out
    }
}

impl Render for ImportPlaylist {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let into = crate::data::import_into::state(cx);
        let body = match (into, self.view.clone()) {
            (Some(state), _) => self.album_status(&state, cx),
            (None, None) if self.shown_mode(cx) == "album" => self.album_pane(cx),
            (None, None) => self.form(cx),
            (None, Some(state)) => match state["phase"].as_str() {
                Some("done") => self.done(&state, cx),
                Some("failed") => self.failed(&state, cx),
                _ => self.progress(&state),
            },
        };
        div().p(px(24.0)).flex().flex_col().children(body)
    }
}
