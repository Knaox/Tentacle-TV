//! Admin › Système › « Base de données » (`DatabaseSection.tsx`), en lecture seule : depuis 1.25 un
//! fichier SQLite — moteur, version, taille, fichier, la pastille d'état, la cause quand il ne
//! s'ouvre pas, l'avertissement d'un partage réseau ; face à un serveur d'avant 1.25 (aucun moteur
//! déclaré), la connexion MariaDB en service, pour mémoire. La migration : `migration.rs`.
use gpui::{Div, ParentElement, Styled, div, px};
use serde_json::Value;
use tentacle_gpui_kit::{i18n, t, theme};

use crate::kit::{self, Tone};

fn text<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or("")
}

/// `null` (ou absent) : serveur d'avant 1.25, sur MariaDB.
fn legacy(database: &Value) -> bool {
    database.get("engine").is_none_or(Value::is_null)
}

/// « 3.46.0 » de SQLite → « SQLite 3.46.0 » ; sans moteur, « 11.4.4-MariaDB-ubu2404 » → « MariaDB
/// 11.4.4 », « 8.0.36 » → « MySQL 8.0.36 » (`formatDatabaseVersion`).
pub fn version_text(raw: &str, engine: Option<&str>) -> String {
    if let Some(engine) = engine {
        return if raw.is_empty() {
            String::new()
        } else {
            format!("{} {raw}", engine_name(engine))
        };
    }
    let numbers: String = {
        let mut parts = Vec::new();
        for part in raw.split('.').take(3) {
            let digits: String = part.chars().take_while(char::is_ascii_digit).collect();
            let whole = digits.len() == part.len();
            if digits.is_empty() {
                break;
            }
            parts.push(digits);
            if !whole {
                break;
            }
        }
        parts.join(".")
    };
    if numbers.is_empty() {
        raw.to_owned()
    } else if raw.to_ascii_lowercase().contains("mariadb") {
        format!("MariaDB {numbers}")
    } else {
        format!("MySQL {numbers}")
    }
}

fn engine_name(engine: &str) -> String {
    if engine.eq_ignore_ascii_case("sqlite") {
        "SQLite".to_owned()
    } else {
        engine.to_owned()
    }
}

/// La pastille de la section (`summarizeDatabase`) : (ton, clé `adminServices:`).
pub fn summary(database: &Value) -> (Tone, &'static str) {
    match text(database, "status") {
        "connected" if database.get("pendingRestart") == Some(&Value::Bool(true)) => (Tone::Warning, "databaseRestart"),
        "connected" if text(database, "storage") == "network" => (Tone::Warning, "databaseOnNetwork"),
        "connected" => (Tone::Success, "databaseConnected"),
        "error" if legacy(database) => (Tone::Error, "databaseDown"),
        "error" => (Tone::Error, "databaseWontOpen"),
        _ => (Tone::Error, "databaseNotConfigured"),
    }
}

/// « 512 octets », « 48,3 ko », « 14,5 Mo », « 1,2 Go » — unités DÉCIMALES, comme `Intl` (`formatBytes`).
pub fn size_text(bytes: f64, french: bool) -> String {
    let size = bytes.max(0.0);
    let units: [(&str, &str, f64); 3] = [("Go", "GB", 1e9), ("Mo", "MB", 1e6), ("ko", "kB", 1e3)];
    let Some((fr, en, scale)) = units.into_iter().find(|(_, _, scale)| size >= *scale) else {
        let whole = size.round();
        return match (french, whole <= 1.0) {
            (true, true) => format!("{whole}\u{a0}octet"),
            (true, false) => format!("{whole}\u{a0}octets"),
            (false, true) if whole == 1.0 => "1 byte".to_owned(),
            (false, _) => format!("{whole} bytes"),
        };
    };
    let value = (size / scale * 10.0).round() / 10.0;
    let mut number = if value.fract() == 0.0 {
        format!("{value:.0}")
    } else {
        format!("{value:.1}")
    };
    if french {
        number = number.replace('.', ",");
        format!("{number}\u{a0}{fr}")
    } else {
        format!("{number} {en}")
    }
}

/// Un terme et sa valeur (`dt` 12 tertiaire, `dd` 14 primaire, chasse fixe pour un chemin, une version).
fn term(label: String, value: String, mono: bool) -> Div {
    let p = theme::palette();
    let mut value_line = div()
        .mt(px(2.0))
        .truncate()
        .text_size(px(15.0))
        .line_height(px(22.0))
        .font_weight(theme::WEIGHT_SEMIBOLD)
        .text_color(p.text_primary);
    if mono {
        value_line = value_line.font_family(theme::FONT_MONO);
    }
    div()
        .min_w_0()
        .flex_1()
        .child(crate::pan::hint(label))
        .child(value_line.child(if value.is_empty() { "—".to_owned() } else { value }))
}

fn sqlite_facts(database: &Value) -> Div {
    let french = matches!(i18n::current_lang(), i18n::Lang::Fr);
    let size = database.get("sizeBytes").and_then(Value::as_f64);
    // Une base qui ne s'ouvre pas et un fichier vide : la taille ne dit rien.
    let size = size
        .filter(|bytes| *bytes > 0.0 || text(database, "status") == "connected")
        .map(|bytes| size_text(bytes, french))
        .unwrap_or_default();
    let mut facts = div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(
            div()
                .flex()
                .gap(px(24.0))
                .child(term(
                    t!("adminServices:databaseEngine"),
                    engine_name(text(database, "engine")),
                    false,
                ))
                .child(term(
                    t!("adminServices:databaseVersion"),
                    text(database, "version").to_owned(),
                    true,
                ))
                .child(term(t!("adminServices:databaseSize"), size, false)),
        )
        .child(term(
            t!("adminServices:databasePath"),
            text(database, "path").to_owned(),
            true,
        ));
    if text(database, "status") == "error" {
        let cause = Some(text(database, "error"))
            .filter(|cause| !cause.is_empty())
            .map_or_else(|| t!("adminServices:databaseErrorLogs"), str::to_owned);
        facts = facts.child(kit::notice(
            Tone::Error,
            Some(t!("adminServices:databaseErrorTitle")),
            cause,
        ));
    }
    if text(database, "storage") == "network" {
        facts = facts.child(kit::notice(
            Tone::Warning,
            Some(t!("adminServices:databaseNetworkTitle")),
            t!("adminServices:databaseNetwork"),
        ));
    }
    facts
}

/// Serveur d'avant 1.25 : la connexion MariaDB en service, pour mémoire.
fn mariadb_facts(database: &Value) -> Div {
    let fields = database.get("fields").filter(|f| f.is_object());
    let field = |key: &str| fields.map(|f| text(f, key).to_owned()).unwrap_or_default();
    let port = fields
        .and_then(|f| f.get("port"))
        .map(|port| port.as_str().map_or_else(|| port.to_string(), str::to_owned))
        .unwrap_or_default();
    div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(
            div()
                .flex()
                .gap(px(24.0))
                .child(term(t!("adminServices:databaseHost"), field("host"), true))
                .child(term(t!("adminServices:databasePort"), port, true))
                .child(term(t!("adminServices:databaseName"), field("database"), true))
                .child(term(t!("adminServices:databaseUser"), field("user"), true))
                .child(term(
                    t!("adminServices:databaseVersion"),
                    version_text(text(database, "version"), None),
                    true,
                )),
        )
        .children(
            (database.get("pendingRestart") == Some(&Value::Bool(true)))
                .then(|| kit::notice(Tone::Warning, None, t!("adminServices:databasePending"))),
        )
}

/// La description de la section, et ce qu'elle montre sous sa pastille.
pub fn description(database: Option<&Value>) -> String {
    if database.is_some_and(legacy) {
        t!("adminServices:databaseDescriptionMariaDb")
    } else {
        t!("adminServices:databaseDescription")
    }
}

pub fn facts(database: &Value) -> Div {
    if legacy(database) {
        mariadb_facts(database)
    } else {
        sqlite_facts(database)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_pill_follows_the_state_of_the_file() {
        let sqlite = |extra: Value| {
            let mut base = json!({ "status": "connected", "engine": "sqlite" });
            base.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
            summary(&base).1
        };
        assert_eq!(sqlite(json!({})), "databaseConnected");
        assert_eq!(sqlite(json!({ "storage": "network" })), "databaseOnNetwork");
        assert_eq!(
            sqlite(json!({ "pendingRestart": true, "storage": "network" })),
            "databaseRestart"
        );
        assert_eq!(sqlite(json!({ "status": "error" })), "databaseWontOpen");
        assert_eq!(summary(&json!({ "status": "error", "engine": null })).1, "databaseDown");
        assert_eq!(summary(&json!({ "status": "unconfigured" })).1, "databaseNotConfigured");
    }

    #[test]
    fn versions_and_sizes_as_the_reference_says_them() {
        assert_eq!(version_text("3.46.0", Some("sqlite")), "SQLite 3.46.0");
        assert_eq!(version_text("11.4.4-MariaDB-ubu2404", None), "MariaDB 11.4.4");
        assert_eq!(version_text("8.0.36", None), "MySQL 8.0.36");
        assert_eq!(version_text("inconnue", None), "inconnue");
        assert_eq!(size_text(5_400_000.0, true), "5,4\u{a0}Mo");
        assert_eq!(size_text(14_000_000.0, false), "14 MB");
        assert_eq!(size_text(48_300.0, true), "48,3\u{a0}ko");
        assert_eq!(size_text(512.0, true), "512\u{a0}octets");
        assert_eq!(size_text(1.0, false), "1 byte");
    }
}
