//! La migration MariaDB → SQLite sur la carte « Base de données » (`MigrationPanel.tsx`, serveur
//! 1.25) : d'où vient la base, la copie du cache en cours — jamais une erreur —, les tables
//! recopiées par précaution, et « Migrer à nouveau » quand l'ancienne base a changé depuis ou n'a
//! jamais été migrée ; le redémarrage est dit AVANT le geste. Le rapport vient de la vue d'ensemble
//! (`database_migration`, lu seulement face à `server.databaseMigration`).
//! Pas encore (`rapport.md`) : la relecture toutes les 5 s pendant la copie du cache.
use gpui::{App, ClickEvent, Div, FontWeight, IntoElement, ParentElement, Styled, Window, div, px};
use serde_json::Value;
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant};
use tentacle_gpui_kit::{i18n, t, theme};

use crate::kit::{self, Tone};
use crate::text::format_long;

/// « Migrer à nouveau » : demandé (la confirmation s'affiche), envoyé, réussi ou refusé.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum Remigrate {
    #[default]
    Idle,
    Asked,
    Busy,
    Done,
    Failed,
}

const LEGACY: [&str; 4] = ["none", "pending", "migrated", "never_migrated"];

fn text<'a>(value: &'a Value, pointer: &str) -> &'a str {
    value.pointer(pointer).and_then(Value::as_str).unwrap_or("")
}

fn number(value: &Value, pointer: &str) -> f64 {
    value.pointer(pointer).and_then(Value::as_f64).unwrap_or(0.0)
}

/// Lecture défensive (`readDatabaseMigration`) : un champ inattendu ne fait pas tomber la page.
pub fn readable(raw: &Value) -> bool {
    LEGACY.contains(&text(raw, "/legacy"))
        && raw.get("cache").is_some_and(Value::is_object)
        && raw.get("removal").is_some()
}

/// Rien à montrer : aucune ancienne base, aucun rapport.
pub fn shown(raw: &Value) -> bool {
    readable(raw) && !(text(raw, "/legacy") == "none" && raw.get("report").is_none_or(Value::is_null))
}

/// « Migrer à nouveau » est proposé : la source est réglée, et elle a changé ou n'a jamais migré.
pub fn offers_remigrate(raw: &Value) -> bool {
    raw.get("sourceConfigured") == Some(&Value::Bool(true))
        && (text(raw, "/sourceCheck/status") == "changed" || text(raw, "/legacy") == "never_migrated")
}

/// `toLocaleString()` d'un entier : « 12 345 » / « 12,345 ».
fn grouped(value: f64, french: bool) -> String {
    let digits = format!("{}", value.max(0.0).round() as u64);
    let separator = if french { '\u{202f}' } else { ',' };
    let mut out = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            out.push(separator);
        }
        out.push(digit);
    }
    out
}

fn duration(ms: f64) -> String {
    if ms < 60_000.0 {
        format!("{:.1} s", ms / 1000.0)
    } else {
        format!("{} min", (ms / 60_000.0).round())
    }
}

fn names(report: &Value, key: &str) -> Vec<String> {
    report
        .get(key)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.as_str().or_else(|| entry.get("table").and_then(Value::as_str)))
        .map(str::to_owned)
        .collect()
}

fn line(text: String, size: f32, color: gpui::Rgba) -> Div {
    div()
        .text_size(px(size))
        .line_height(px(size * 1.6))
        .text_color(color)
        .child(text)
}

type Click = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

fn remigrate_block(state: Remigrate, ask: Click, confirm: Click) -> Div {
    if state == Remigrate::Done {
        return kit::notice(
            Tone::Info,
            None,
            format!(
                "{} {}",
                t!("adminPlugins:restarting"),
                t!("adminPlugins:restartingBody")
            ),
        );
    }
    let mut body = div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(t!("adminDatabaseMigration:remigrateBody"));
    if state == Remigrate::Idle {
        body = body.child(
            div().child(
                Button::new("db-remigrate-ask", t!("adminDatabaseMigration:remigrateButton"))
                    .variant(ButtonVariant::Soft)
                    .size(ButtonSize::Small)
                    .on_click(ask),
            ),
        );
    } else {
        let busy = state == Remigrate::Busy;
        body = body
            .child(format!(
                "{} {}",
                t!("adminDatabaseMigration:remigrateConfirm"),
                t!("adminPlugins:restartConfirmBody")
            ))
            .child(
                div().child(
                    Button::new(
                        "db-remigrate-go",
                        if busy {
                            t!("adminPlugins:restartRequesting")
                        } else {
                            t!("adminPlugins:restartNow")
                        },
                    )
                    .variant(ButtonVariant::Solid)
                    .size(ButtonSize::Small)
                    .disabled(busy)
                    .on_click(confirm),
                ),
            )
            .children((state == Remigrate::Failed).then(|| {
                line(
                    t!("adminDatabaseMigration:remigrateFailed"),
                    14.0,
                    theme::palette().status_error_fg,
                )
            }));
    }
    kit::notice_with(
        Tone::Warning,
        Some(t!("adminDatabaseMigration:remigrateTitle")),
        body.into_any_element(),
    )
}

/// Le panneau, sous les faits de la base ; rien s'il n'y a rien à dire.
pub fn panel(raw: &Value, state: Remigrate, ask: Click, confirm: Click) -> Option<Div> {
    if !shown(raw) {
        return None;
    }
    let p = theme::palette();
    let french = matches!(i18n::current_lang(), i18n::Lang::Fr);
    let mut block = div()
        .mt(px(16.0))
        .pt(px(16.0))
        .border_t_1()
        .border_color(p.border_subtle)
        .flex()
        .flex_col()
        .gap(px(12.0));
    let report = raw.get("report").filter(|r| r.is_object());
    if let Some(report) = report {
        if report.get("sourceEmpty") == Some(&Value::Bool(true)) {
            block = block.child(line(t!("adminDatabaseMigration:sourceEmpty"), 14.0, p.text_secondary));
        } else {
            let source = format!(
                "{} : {} — {}:{}/{}",
                t!("adminDatabaseMigration:sourceLabel"),
                text(report, "/sourceVersion"),
                text(report, "/source/host"),
                report
                    .pointer("/source/port")
                    .map_or_else(String::new, |port| port.to_string()),
                text(report, "/source/database"),
            );
            let done = format_long(number(report, "/finishedAt"));
            block = block.child(
                div()
                    .child(
                        line(t!("adminDatabaseMigration:doneOn", date = done), 14.0, p.text_primary)
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(line(
                        t!(
                            "adminDatabaseMigration:doneFacts",
                            tables = format!("{}", number(report, "/tables")),
                            rows = grouped(number(report, "/rows"), french),
                            duration = duration(number(report, "/durationMs"))
                        ),
                        14.0,
                        p.text_secondary,
                    ))
                    .child(
                        line(source, 12.0, p.text_tertiary)
                            .mt(px(4.0))
                            .font_family(theme::FONT_MONO),
                    ),
            );
        }
    }
    if text(raw, "/cache/phase") == "running" {
        let percent = format!("{}", number(raw, "/cache/percent"));
        block = block.child(kit::notice(
            Tone::Info,
            Some(t!("adminDatabaseMigration:cacheRunning", percent = percent)),
            t!("adminDatabaseMigration:cacheRunningHint"),
        ));
    }
    if let Some(report) = report {
        for key in ["unrecognized", "retired", "refused"] {
            let list = names(report, key);
            if !list.is_empty() {
                let said = t!(&format!("adminDatabaseMigration:{key}"), names = list.join(", "));
                block = block.child(line(said, 12.0, p.text_tertiary));
            }
        }
    }
    if offers_remigrate(raw) {
        block = block.child(remigrate_block(state, ask, confirm));
    }
    Some(block)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn summary(extra: Value) -> Value {
        let mut base = json!({ "legacy": "migrated", "sourceConfigured": true, "cache": { "phase": "done" },
            "removal": {}, "report": null, "sourceCheck": null });
        base.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        base
    }

    #[test]
    fn what_shows_and_when_to_migrate_again() {
        assert!(!readable(&json!({ "legacy": "autre", "cache": {}, "removal": {} })));
        assert!(!shown(&summary(json!({ "legacy": "none" }))));
        assert!(shown(&summary(json!({ "legacy": "none", "report": { "tables": 3 } }))));
        assert!(!offers_remigrate(&summary(json!({}))));
        assert!(offers_remigrate(&summary(
            json!({ "sourceCheck": { "status": "changed", "why": "data" } })
        )));
        assert!(offers_remigrate(&summary(json!({ "legacy": "never_migrated" }))));
        assert!(!offers_remigrate(&summary(
            json!({ "legacy": "never_migrated", "sourceConfigured": false })
        )));
    }

    #[test]
    fn numbers_as_the_reference_says_them() {
        assert_eq!(grouped(1_234_567.0, true), "1\u{202f}234\u{202f}567");
        assert_eq!(grouped(980.0, false), "980");
        assert_eq!(grouped(12_345.0, false), "12,345");
        assert_eq!(duration(2_340.0), "2.3 s");
        assert_eq!(duration(185_000.0), "3 min");
        let report = json!({ "refused": [{ "table": "a", "reason": "x" }], "retired": ["b", "c"] });
        assert_eq!(names(&report, "refused"), vec!["a".to_owned()]);
        assert_eq!(names(&report, "retired"), vec!["b".to_owned(), "c".to_owned()]);
    }
}
