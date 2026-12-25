//! Les DÉTAILS techniques d'un échec (`problems/problemDetails.ts`, shared) — repliés sous
//! « Détails », avec « Copier » : la seule trace qu'un spectateur puisse transmettre à
//! l'administrateur. Jamais un secret : les jetons sont masqués (`redact_secrets`) AVANT d'être
//! montrés ou copiés. La traduction des lignes (`detailText`, `problemCopyText`) est à la plateforme,
//! qui passe la sienne à `detail_text` et `problem_copy_text`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::raw::{ProblemFacts, StreamForm};
use super::redact::redact_secrets;
use super::types::{ProblemDetail, ProblemModel, ProblemValue, ProblemValues};
use crate::extensions::text::{utf16_len, utf16_prefix};
use crate::playback::js_number::js_number_string;
use crate::text::{is_js_whitespace, js_trim};

/// Un message brut, sans secret ni longueur démesurée (300 unités UTF-16 au plus).
fn clean_message(message: &str) -> String {
    let redacted = redact_secrets(message);
    let mut flat = String::with_capacity(redacted.len());
    let mut in_space = false;
    for c in redacted.chars() {
        if is_js_whitespace(c) {
            if !in_space {
                flat.push(' ');
            }
            in_space = true;
        } else {
            flat.push(c);
            in_space = false;
        }
    }
    let flat = js_trim(&flat);
    if utf16_len(flat) > 300 {
        format!("{}…", utf16_prefix(flat, 297))
    } else {
        flat.to_owned()
    }
}

fn stream_key(stream: StreamForm) -> &'static str {
    match stream {
        StreamForm::Direct => "errors:streamDirect",
        StreamForm::Transcode => "errors:streamTranscode",
        StreamForm::Local => "errors:streamLocal",
    }
}

fn line(key: &str, name: &str, value: ProblemValue) -> ProblemDetail {
    ProblemDetail {
        key: key.to_owned(),
        values: ProblemValues::from([(name.to_owned(), value)]),
    }
}

fn text(value: impl Into<String>) -> ProblemValue {
    ProblemValue::Text(value.into())
}

/// `problemDetails` : les lignes, dans l'ordre où l'administrateur les lit.
pub fn problem_details(facts: &ProblemFacts) -> Vec<ProblemDetail> {
    let mut lines = Vec::new();
    if let Some(status) = facts.status {
        lines.push(line("errors:detailHttp", "status", ProblemValue::Number(status)));
    }
    if let Some(status) = facts.source_status {
        lines.push(line("errors:detailSource", "status", ProblemValue::Number(status)));
    }
    if let Some(code) = facts.jellyfin_error_code.as_deref().filter(|code| !code.is_empty()) {
        lines.push(line("errors:detailJellyfin", "code", text(code)));
    }
    if let Some(engine) = facts.engine.as_deref().filter(|engine| !engine.is_empty()) {
        lines.push(line("errors:detailEngine", "engine", text(engine)));
    }
    if let Some(stream) = facts.stream {
        lines.push(line("errors:detailStream", "stream", text(stream_key(stream))));
    }
    match &facts.code {
        Some(ProblemValue::Text(code)) if !code.is_empty() => {
            lines.push(line("errors:detailCode", "code", text(code.as_str())));
        }
        Some(ProblemValue::Number(code)) => {
            lines.push(line("errors:detailCode", "code", text(js_number_string(*code))))
        }
        _ => {}
    }
    if let Some(request) = facts.request.as_deref().filter(|request| !request.is_empty()) {
        lines.push(line("errors:detailRequest", "request", text(clean_message(request))));
    }
    if let Some(message) = facts.message.as_deref().filter(|message| !message.is_empty()) {
        lines.push(line("errors:detailMessage", "message", text(clean_message(message))));
    }
    if let Some(app) = facts.app.as_deref().filter(|app| !app.is_empty()) {
        lines.push(line("errors:detailApp", "app", text(app)));
    }
    lines
}

/// La traduction de la plateforme : une clé qualifiée (« errors:detailHttp ») et ses valeurs, en texte.
pub type ProblemTranslate = dyn Fn(&str, &[(String, String)]) -> String;

/// Une valeur d'une ligne : un texte à dire tel quel, ou une clé à traduire elle aussi (`stream`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", content = "value", rename_all = "camelCase")]
#[ts(export)]
pub enum ProblemLineValue {
    Text(String),
    Key(String),
}

/// Une ligne à traduire par la plateforme : sa clé qualifiée, et ses valeurs nommées.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ProblemLine {
    pub key: String,
    pub values: BTreeMap<String, ProblemLineValue>,
}

impl ProblemLine {
    fn translated(&self, translate: &ProblemTranslate) -> String {
        let values: Vec<(String, String)> = self
            .values
            .iter()
            .map(|(name, value)| {
                let shown = match value {
                    ProblemLineValue::Key(key) => translate(key, &[]),
                    ProblemLineValue::Text(text) => text.clone(),
                };
                (name.clone(), shown)
            })
            .collect();
        translate(&self.key, &values)
    }
}

/// La ligne que dit un détail — une valeur qui est elle-même une clé se traduit aussi.
pub fn detail_line(detail: &ProblemDetail) -> ProblemLine {
    let values = detail
        .values
        .iter()
        .map(|(name, value)| {
            let shown = match value {
                ProblemValue::Text(key) if key.starts_with("errors:") => ProblemLineValue::Key(key.clone()),
                ProblemValue::Text(text) => ProblemLineValue::Text(text.clone()),
                ProblemValue::Number(number) => ProblemLineValue::Text(js_number_string(*number)),
            };
            (name.clone(), shown)
        })
        .collect();
    ProblemLine {
        key: detail.key.clone(),
        values,
    }
}

/// Les lignes de « Copier » : quoi, pourquoi, les détails — une par ligne du presse-papiers.
pub fn problem_copy_lines(model: &ProblemModel) -> Vec<ProblemLine> {
    let values = model
        .values
        .iter()
        .map(|(name, value)| {
            let shown = match value {
                ProblemValue::Text(text) => text.clone(),
                ProblemValue::Number(number) => js_number_string(*number),
            };
            (name.clone(), ProblemLineValue::Text(shown))
        })
        .collect();
    let mut lines = vec![
        ProblemLine {
            key: model.title_key.clone(),
            values: BTreeMap::new(),
        },
        ProblemLine {
            key: model.reason_key.clone(),
            values,
        },
    ];
    lines.extend(model.details.iter().map(detail_line));
    lines
}

/// `detailText` : une ligne traduite. `translate` reçoit la clé qualifiée et ses valeurs, en texte.
pub fn detail_text(detail: &ProblemDetail, translate: &ProblemTranslate) -> String {
    detail_line(detail).translated(translate)
}

/// `problemCopyText` : ce que « Copier » met dans le presse-papiers.
pub fn problem_copy_text(model: &ProblemModel, translate: &ProblemTranslate) -> String {
    let lines: Vec<String> = problem_copy_lines(model)
        .iter()
        .map(|line| line.translated(translate))
        .collect();
    lines.join("\n")
}
